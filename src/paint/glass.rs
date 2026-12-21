//! Rounded lenses for the native layered windows. The only sampled image is
//! Island's own wallpaper. Windows behind the panel are never captured.
use super::{Box4, Paint, Pixels};

#[derive(Clone, Copy, Default, PartialEq)]
pub struct View {
    pub origin: [i32; 2],
    pub screen: [i32; 2],
    pub scale: f32,
    pub over_desktop: bool,
    pub pointer: Option<[f32; 2]>,
}
#[derive(Clone, Copy, PartialEq)]
struct Lens {
    origin: [i32; 2],
    screen: [i32; 2],
    scale: f32,
    backdrop: bool,
    dark: bool,
    shape: Box4,
    radius: f32,
    tip: Option<f32>,
}
#[derive(Default)]
pub(super) struct Optics {
    paper: Option<Pixels>,
    keys: [Option<Lens>; 2],
}
impl Optics {
    pub(super) fn change(&mut self, src: &Pixels) {
        // Retain a compact, low-pass version when the full preview is released.
        let w = src.w.div_ceil(2);
        let h = src.h.div_ceil(2);
        let mut bytes = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let a = (y * 2 * src.w + x * 2) as usize * 4;
                let b = a + if x * 2 + 1 < src.w { 4 } else { 0 };
                let dy = if y * 2 + 1 < src.h {
                    src.w as usize * 4
                } else {
                    0
                };
                for c in 0..3 {
                    let sum = [a, b, a + dy, b + dy]
                        .iter()
                        .map(|i| src.bytes[i + c] as u16)
                        .sum::<u16>();
                    bytes.push((sum / 4) as u8);
                }
                bytes.push(255)
            }
        }
        self.paper = Some(Pixels { w, h, bytes });
        self.keys = [None, None];
    }
}
// Signed distance and outward unit normal of a continuous rounded rectangle.
fn edge(px: f32, py: f32, [x, y, w, h]: Box4, r: f32) -> (f32, f32, f32) {
    let dx = px - x - w * 0.5;
    let dy = py - y - h * 0.5;
    let u = dx.abs() - w * 0.5 + r;
    let v = dy.abs() - h * 0.5 + r;
    if u > 0. && v > 0. {
        let len = (u * u + v * v).sqrt();
        (len - r, dx.signum() * u / len, dy.signum() * v / len)
    } else if u > v {
        (u - r, dx.signum(), 0.)
    } else {
        (v - r, 0., dy.signum())
    }
}
fn paper_sample(p: &Pixels, x: f32, y: f32) -> [f32; 3] {
    let x = x.clamp(0., (p.w - 1) as f32);
    let y = y.clamp(0., (p.h - 1) as f32);
    let u = x.fract();
    let v = y.fract();
    let i = x as u32;
    let j = y as u32;
    let a = ((j * p.w + i) * 4) as usize;
    let b = a + if i + 1 < p.w { 4 } else { 0 };
    let dy = if j + 1 < p.h { p.w as usize * 4 } else { 0 };
    std::array::from_fn(|c| {
        let row = |s: usize| p.bytes[a + c + s] as f32 * (1. - u) + p.bytes[b + c + s] as f32 * u;
        row(0) * (1. - v) + row(dy) * v
    })
}
fn raster(key: Lens, paper: Option<&Pixels>, bounds: Box4) -> Pixels {
    let [ox, oy, bw, bh] = bounds;
    let density = key.scale.clamp(1., 1.6);
    let w = (bw * density).ceil() as u32;
    let h = (bh * density).ceil() as u32;
    let mut bytes = vec![0u8; (w * h * 4) as usize];
    let [sw, sh] = key.screen.map(|n| n.max(1) as f32);
    let fit = paper.map_or(1., |p| (sw / p.w as f32).max(sh / p.h as f32));
    let panel = key.tip.is_some();
    for j in 0..h {
        for i in 0..w {
            let x = ox + (i as f32 + 0.5) / density;
            let y = oy + (j as f32 + 0.5) / density;
            let (mut d, mut nx, mut ny) = edge(x, y, key.shape, key.radius);
            if let Some(tip) = key.tip {
                let a = (x - tip).abs();
                let arrow = (a + 1.06 * (key.shape[1] - y) - 14.) * 0.69;
                if arrow < d && y < key.shape[1] + 3. {
                    d = arrow;
                    nx = 0.69 * (x - tip).signum();
                    ny = -0.724;
                }
            }
            let offset = ((j * w + i) * 4) as usize;
            let pixel = &mut bytes[offset..offset + 4];
            if d > 0.5 {
                let shade = (1. - (d + ny * 2.5).max(0.) / 7.).max(0.);
                pixel[3] = (38. * shade * shade) as u8;
                continue;
            }
            let coverage = (0.5 - d * density).clamp(0., 1.);
            let depth = (-d).max(0.);
            // Snell's law for a circular meniscus, fading to a flat center.
            let rim = (1. - depth / if panel { 16. } else { 11. }).clamp(0., 0.997);
            let cosine = (1. - rim * rim).sqrt();
            let sin_t = rim / 1.46;
            let cos_t = (1. - sin_t * sin_t).sqrt();
            let bend = (rim * cos_t - cosine * sin_t) / (cosine * cos_t + rim * sin_t);
            let shift = bend * (6. + cosine * 10.);
            let mut col = [205., 207., 214.];
            let mut alpha = if panel { 0.58 } else { 0.18 };
            if let Some(p) = paper.filter(|_| key.backdrop) {
                let cx = (key.origin[0] as f32 + (x - nx * shift) * key.scale - sw * 0.5) / fit
                    + p.w as f32 * 0.5;
                let cy = (key.origin[1] as f32 + (y - ny * shift) * key.scale - sh * 0.5) / fit
                    + p.h as f32 * 0.5;
                let center = paper_sample(p, cx, cy);
                let blur = if panel { 1.7 } else { 2.6 };
                let neighbours = [
                    paper_sample(p, cx - blur, cy),
                    paper_sample(p, cx + blur, cy),
                    paper_sample(p, cx, cy - blur),
                    paper_sample(p, cx, cy + blur),
                ];
                for k in 0..3 {
                    let diffuse =
                        (center[k] * 2. + neighbours.iter().map(|s| s[k]).sum::<f32>()) / 6.;
                    col[k] =
                        diffuse * if panel { 0.82 } else { 0.84 } + if panel { 35. } else { 32. };
                }
                alpha = if panel { 0.52 } else { 0.39 } + rim * 0.36;
            }
            // Keep text readable on both very pale and dark wallpapers. Tone
            // mapping retains local chroma instead of using a uniform grey fill.
            let luminance = col[0] * 0.072 + col[1] * 0.715 + col[2] * 0.213;
            if key.dark {
                let gain = if panel { 0.29 } else { 0.43 };
                for (v, tint) in col.iter_mut().zip([10., 6., 5.]) {
                    *v = *v * gain + tint;
                }
                alpha = if panel {
                    0.70 + 0.15 * (luminance / 255.)
                } else {
                    0.52
                } + rim * 0.12;
            } else if panel {
                let lift = (162. - luminance).max(0.);
                for v in &mut col {
                    *v += lift;
                }
                alpha = alpha.max((0.50 + lift / 340.).min(0.85));
            }
            let light = (-0.52 * nx - 0.85 * ny).abs();
            let line = (1. - (depth - 0.45).abs() * 1.25).max(0.);
            let glint = (0.15 + 0.43 * light.powi(4)) * line + 0.085 * rim.powi(5);
            let shade = 0.12 * rim.powi(3) * (1. - line);
            let opacity = (alpha + (1. - alpha) * glint) * coverage;
            for k in 0..3 {
                let tint = col[k] * (1. - shade);
                pixel[k] = ((tint + (255. - tint) * glint).clamp(0., 255.) * opacity) as u8;
            }
            pixel[3] = (255. * opacity) as u8;
        }
    }
    Pixels { w, h, bytes }
}
impl Paint {
    pub fn glass(&mut self, shape: Box4, radius: f32, tip: Option<f32>) {
        let v = self.view;
        let key = Lens {
            origin: v.origin,
            screen: v.screen,
            scale: v.scale,
            backdrop: v.over_desktop,
            dark: self.dark,
            shape,
            radius,
            tip,
        };
        let index = usize::from(tip.is_some());
        let name = ["$dock", "$panel"][index];
        let [x, y, w, h] = shape;
        let top = if tip.is_some() { 16. } else { 6. };
        let bounds = [x - 6., y - top, w + 12., h + top + 8.];
        if self.optics.keys[index] != Some(key) {
            let pixels = raster(key, self.optics.paper.as_ref(), bounds);
            if self.insert(name, pixels).is_ok() {
                self.optics.keys[index] = Some(key)
            }
        }
        if !self.image(name, bounds) {
            self.fill(shape, radius, 0xb1bac7, 0.82)
        }
        // Repaint only the narrow piece of rim near the pointer. The optical
        // displacement texture stays cached even during pointer motion.
        if let Some([px, py]) = v.pointer {
            let dx = px.clamp(x + radius + 16., x + w - radius - 16.);
            for yy in [y + 0.4, y + h - 1.2] {
                let amplitude = (1. - (yy - py).abs() / 110.).max(0.) * 0.24;
                for i in 1..=5 {
                    let width =
                        (i as f32 * 11.).min(2. * (dx - x - radius).min(x + w - dx - radius));
                    self.fill(
                        [dx - width * 0.5, yy, width, 0.85],
                        0.4,
                        0xffffff,
                        amplitude / 4.,
                    );
                }
            }
        }
    }
    pub fn rim(&self, b: Box4, r: f32, c: u32, a: f32, width: f32) {
        use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
        unsafe {
            self.brush.SetColor(&super::color(c, a * self.alpha));
            self.dc.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: super::rect(b),
                    radiusX: r,
                    radiusY: r,
                },
                &self.brush,
                width,
                None,
            );
        }
    }
}
#[test]
fn lens_has_clear_center_and_rounded_corners() {
    let key = Lens {
        origin: [0, 0],
        screen: [320, 200],
        scale: 1.,
        backdrop: false,
        dark: false,
        shape: [10., 10., 120., 48.],
        radius: 18.,
        tip: None,
    };
    let image = raster(key, None, [0., 0., 140., 68.]);
    assert_eq!(image.bytes[3], 0);
    let center = image.bytes[(34 * 140 + 70) * 4 + 3];
    assert!((25..80).contains(&center));
    assert!(image.bytes[(10 * 140 + 70) * 4 + 3] > center);
}
