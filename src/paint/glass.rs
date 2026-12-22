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
    keys: [Option<Lens>; 3],
}
impl Optics {
    pub(super) fn change(&mut self, src: &Pixels) -> Pixels {
        // A small Gaussian pyramid level gives the glass a continuous backdrop.
        // Retain only the filtered level when activation releases the preview.
        let src =
            image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(src.w, src.h, src.bytes.as_slice())
                .unwrap();
        let (w, h) = (src.width().div_ceil(4), src.height().div_ceil(4));
        let soft = image::imageops::resize(&src, w, h, image::imageops::FilterType::Triangle);
        let bytes = image::imageops::blur(&soft, 2.05).into_raw();
        self.paper = Some(Pixels { w, h, bytes });
        self.keys = [None; 3];
        let thumb = image::imageops::resize(&src, 320, 226, image::imageops::FilterType::Triangle);
        Pixels {
            w: 320,
            h: 226,
            bytes: thumb.into_raw(),
        }
        .rounded(0.16)
    }
}
#[repr(C)]
struct Surface {
    shape: Box4,
    bounds: Box4,
    radius: f32,
    tip: f32,
    density: f32,
    scale: f32,
    x: i32,
    y: i32,
    sw: i32,
    sh: i32,
    dark: i32,
}
#[repr(C)]
pub(super) struct Capsule {
    pub rect: Box4,
    pub strength: f32,
    pub lift: f32,
    pub radius: f32,
}
#[repr(i32)]
#[derive(Clone, Copy)]
pub enum Component {
    Tile,
    Primary,
    Neutral,
    Radio,
    Moon,
    Inactive,
    Sky,
    SwitchOn,
    SwitchOff,
    IslandCard,
    Preview,
}
unsafe extern "C" {
    fn component(
        dc: *mut std::ffi::c_void,
        brush: *mut std::ffi::c_void,
        kind: Component,
        b: Box4Native,
        dark: i32,
        alpha: f32,
    );
    fn surface(s: *const Surface, dst: *mut u8, w: i32, h: i32, src: *const u8, pw: i32, ph: i32);
    #[cfg(test)]
    fn tint(bgra: *mut f32, panel: i32, dark: i32, wallpaper: i32);
    fn refract(frame: *mut u8, w: i32, h: i32, scratch: *mut u8, lens: *const Capsule, dpi: f32);
    fn control_symbol(
        dc: *mut std::ffi::c_void,
        brush: *mut std::ffi::c_void,
        kind: i32,
        b: Box4Native,
        color: u32,
        alpha: f32,
    );
}
#[repr(C)]
struct Box4Native(Box4);
#[cfg(test)]
fn material(sample: Option<[f32; 3]>, panel: bool, dark: bool) -> ([f32; 3], f32) {
    let [b, g, r] = sample.unwrap_or_default();
    let mut col = [b, g, r, 0.];
    unsafe {
        tint(
            col.as_mut_ptr(),
            panel as i32,
            dark as i32,
            sample.is_some() as i32,
        )
    }
    ([col[0], col[1], col[2]], col[3])
}
fn raster(key: Lens, paper: Option<&Pixels>, bounds: Box4) -> Pixels {
    let density = key.scale.clamp(1., 2.);
    let w = (bounds[2] * density).ceil() as u32;
    let h = (bounds[3] * density).ceil() as u32;
    let mut bytes = vec![0u8; (w * h * 4) as usize];
    let s = Surface {
        shape: key.shape,
        bounds,
        radius: key.radius,
        tip: key.tip.unwrap_or(-1.),
        density,
        scale: key.scale,
        x: key.origin[0],
        y: key.origin[1],
        sw: key.screen[0].max(1),
        sh: key.screen[1].max(1),
        dark: key.dark as i32,
    };
    let (src, pw, ph) = paper
        .filter(|p| key.backdrop && p.w > 0 && p.h > 0)
        .map_or((std::ptr::null(), 0, 0), |p| {
            (p.bytes.as_ptr(), p.w as i32, p.h as i32)
        });
    // The destination and optional wallpaper have independent, tightly packed rows.
    unsafe { surface(&s, bytes.as_mut_ptr(), w as i32, h as i32, src, pw, ph) }
    Pixels { w, h, bytes }
}
impl Paint {
    pub fn component(&self, b: Box4, kind: Component, dark: bool) {
        use windows::core::Interface;
        if self.contrast {
            let r = 16f32.min(b[3] * 0.5);
            self.fill(b, r, 0, 1.);
            self.rim(b, r, 0xffffff, 1., 1.5);
            return;
        }
        unsafe {
            component(
                self.dc.as_raw(),
                self.brush.as_raw(),
                kind,
                Box4Native(b),
                dark as i32,
                self.alpha,
            )
        }
    }
    pub fn symbol(&self, b: Box4, kind: i32, color: u32) {
        use windows::core::Interface;
        unsafe {
            control_symbol(
                self.dc.as_raw(),
                self.brush.as_raw(),
                kind,
                Box4Native(b),
                color,
                self.alpha,
            )
        }
    }
    pub fn lens(&mut self, rect: Box4, strength: f32, lift: f32, radius: f32) {
        if strength > 0. && !self.contrast {
            // The optical pass runs in framebuffer space after Direct2D restores
            // its transform. Keep it aligned during panel transitions and zoom.
            let mut m = windows::Foundation::Numerics::Matrix3x2::default();
            unsafe { self.dc.GetTransform(&mut m) };
            let [x, y, w, h] = rect;
            let rect = [x * m.M11 + m.M31, y * m.M22 + m.M32, w * m.M11, h * m.M22];
            let radius = radius * m.M11.min(m.M22);
            self.lenses.push(Capsule {
                rect,
                strength: strength * self.alpha,
                lift,
                radius,
            })
        }
    }
    pub(super) fn composite(&mut self, f: &super::Frame) {
        if self.lenses.is_empty() {
            return;
        }
        // EndDraw and GdiFlush must precede DIB access. The frame stays alive
        // until all lenses have sampled their private region of the last pass.
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::GdiFlush();
        }
        for lens in &self.lenses {
            let w = (((lens.rect[2] + 16.) * self.dpi).ceil() as i32 + 3).min(f.w);
            let h = (((lens.rect[3] + 18.) * self.dpi).ceil() as i32 + 3).min(f.h);
            if w <= 0 || h <= 0 {
                continue;
            }
            self.scratch.resize((w * h * 4) as usize, 0);
            unsafe {
                refract(
                    f.bits.cast(),
                    f.w,
                    f.h,
                    self.scratch.as_mut_ptr(),
                    lens,
                    self.dpi,
                )
            }
        }
    }
}
impl Paint {
    pub fn glass(&mut self, shape: Box4, radius: f32, tip: Option<f32>) {
        self.draw_surface(shape, radius, tip, usize::from(tip.is_some()));
    }
    pub fn sheet(&mut self, shape: Box4, radius: f32) {
        self.draw_surface(shape, radius, None, 2);
    }
    fn draw_surface(&mut self, shape: Box4, radius: f32, tip: Option<f32>, index: usize) {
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
        let name = ["$dock", "$panel", "$sheet"][index];
        let [x, y, w, h] = shape;
        let top = if tip.is_some() { 16. } else { 6. };
        let bounds = if index == 2 {
            shape
        } else {
            [x - 6., y - top, w + 12., h + top + 8.]
        };
        if self.optics.keys[index] != Some(key) {
            let pixels = raster(key, self.optics.paper.as_ref(), bounds);
            if self.insert(name, pixels).is_ok() {
                self.optics.keys[index] = Some(key)
            }
        }
        if !self.image(name, bounds) {
            self.fill(
                shape,
                radius,
                if self.dark { 0x24252c } else { 0xe0e4ed },
                0.91,
            )
        }
        // Repaint only the narrow piece of rim near the pointer. The optical
        // displacement texture stays cached even during pointer motion.
        if let Some([px, py]) = v.pointer
            && w > 2. * (radius + 16.)
        {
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
fn label_contrast_on_extreme_backdrops() {
    let luminance = |rgb: [f32; 3]| -> f32 {
        let [b, g, r] = rgb.map(|v| {
            let s = v / 255.;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        r * 0.2126 + g * 0.7152 + b * 0.0722
    };
    for dark in [false, true] {
        let text = luminance(if dark {
            [235., 229., 227.]
        } else {
            [41., 32., 28.]
        });
        for r in [0., 255.] {
            for g in [0., 255.] {
                for b in [0., 255.] {
                    for sample in [None, Some([b, g, r])] {
                        let (col, alpha) = material(sample, true, dark);
                        for behind in [0., 255.] {
                            let tile = if dark { 0.045 } else { 0.09 };
                            let bg = luminance(col.map(|c| {
                                (c * alpha + behind * (1. - alpha)) * (1. - tile) + 255. * tile
                            }));
                            let ratio = (text.max(bg) + 0.05) / (text.min(bg) + 0.05);
                            assert!(ratio >= 4.5, "{dark} {sample:?} {ratio}");
                        }
                    }
                }
            }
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
