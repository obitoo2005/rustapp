mod glass;
pub use glass::{Component, View};
use std::{collections::HashMap, path::Path};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            Gdi::*,
        },
        UI::WindowsAndMessaging::*,
    },
    core::*,
};
pub type Box4 = [f32; 4];
pub const WHITE: u32 = 0xffffff;
pub const SOFT: u32 = 0xb4b4bb;
pub const BLUE: u32 = 0x139dff;
fn rect([x, y, w, h]: Box4) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn color(c: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (c >> 16 & 255) as f32 / 255.,
        g: (c >> 8 & 255) as f32 / 255.,
        b: (c & 255) as f32 / 255.,
        a,
    }
}
fn pixel() -> D2D1_PIXEL_FORMAT {
    D2D1_PIXEL_FORMAT {
        format: DXGI_FORMAT_B8G8R8A8_UNORM,
        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
    }
}

pub struct Pixels {
    w: u32,
    h: u32,
    bytes: Vec<u8>,
}
impl Pixels {
    pub fn decode(data: &[u8], limit: u32) -> Option<Self> {
        if data.len() > 24 * 1024 * 1024 {
            return None;
        }
        let mut r = image::ImageReader::new(std::io::Cursor::new(data))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(128 * 1024 * 1024);
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        r.limits(limits);
        let img = r.decode().ok()?;
        let mut img = if img.width().max(img.height()) > limit {
            img.thumbnail(limit, limit)
        } else {
            img
        }
        .into_rgba8();
        let (w, h) = img.dimensions();
        for p in img.pixels_mut() {
            p.0.swap(0, 2);
            for i in 0..3 {
                p.0[i] = (p.0[i] as u16 * p.0[3] as u16 / 255) as u8
            }
        }
        Some(Self {
            w,
            h,
            bytes: img.into_raw(),
        })
    }
    pub fn rounded(mut self, radius: f32) -> Self {
        let r = (self.w.min(self.h) as f32 * radius).max(0.);
        for y in 0..self.h {
            for x in 0..self.w {
                let dx = (r - x.min(self.w - 1 - x) as f32).max(0.);
                let dy = (r - y.min(self.h - 1 - y) as f32).max(0.);
                let amount = (r + 0.5 - dx.hypot(dy)).clamp(0., 1.);
                let i = ((y * self.w + x) * 4) as usize;
                for channel in &mut self.bytes[i..i + 4] {
                    *channel = (*channel as f32 * amount) as u8;
                }
            }
        }
        self
    }
    pub fn file(path: &Path, limit: u32) -> Option<Self> {
        if path.metadata().ok()?.len() > 24 * 1024 * 1024 {
            return None;
        }
        Self::decode(&std::fs::read(path).ok()?, limit)
    }
}

// The UI thread exclusively owns the D2D target and its device-dependent cache.
pub struct Paint {
    optics: glass::Optics,
    lenses: Vec<glass::Capsule>,
    scratch: Vec<u8>,
    dpi: f32,
    pub view: View,
    pub dark: bool,
    dc: ID2D1DCRenderTarget,
    dw: IDWriteFactory,
    brush: ID2D1SolidColorBrush,
    fonts: HashMap<(u32, bool, u8, i32), IDWriteTextFormat>,
    images: HashMap<String, ID2D1Bitmap>,
    pub alpha: f32,
    pub contrast: bool,
    pub rtl: bool,
}
pub struct Frame {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut std::ffi::c_void,
    w: i32,
    h: i32,
}
impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp);
            let _ = DeleteDC(self.dc);
        }
    }
}
impl Frame {
    /// Copy an opaque native control into the Windows owner-draw context.
    pub fn blit(&self, target: HDC, x: i32, y: i32) -> Result<()> {
        unsafe { BitBlt(target, x, y, self.w, self.h, self.dc, 0, 0, SRCCOPY) }
    }
    /// Capture the client and child controls of our own Settings dialog
    /// without the title-bar offset that DefWindowProc(WM_PRINT) adds to children.
    pub fn print_client(&mut self, h: HWND) {
        struct Ctx {
            parent: HWND,
            dc: HDC,
        }
        unsafe extern "system" fn paint_child(child: HWND, data: LPARAM) -> BOOL {
            unsafe {
                let ctx = &*(data.0 as *const Ctx);
                if GetParent(child) != ctx.parent || !IsWindowVisible(child).as_bool() {
                    return TRUE;
                }
                let mut pt = [POINT::default()];
                MapWindowPoints(child, ctx.parent, &mut pt);
                let mut old = POINT::default();
                let _ = SetViewportOrgEx(ctx.dc, pt[0].x, pt[0].y, Some(&mut old));
                SendMessageW(
                    child,
                    WM_PRINT,
                    WPARAM(ctx.dc.0 as usize),
                    LPARAM((PRF_CLIENT | PRF_ERASEBKGND) as isize),
                );
                let _ = SetViewportOrgEx(ctx.dc, old.x, old.y, None);
                TRUE
            }
        }
        unsafe {
            SendMessageW(h, WM_ERASEBKGND, WPARAM(self.dc.0 as usize), LPARAM(0));
            SendMessageW(
                h,
                WM_PRINTCLIENT,
                WPARAM(self.dc.0 as usize),
                LPARAM(PRF_CLIENT as isize),
            );
            let ctx = Ctx {
                parent: h,
                dc: self.dc,
            };
            let _ = EnumChildWindows(h, Some(paint_child), LPARAM((&ctx as *const Ctx) as isize));
            let _ = GdiFlush();
            // GDI text and edit controls leave the DIB alpha byte undefined.
            let bytes = std::slice::from_raw_parts_mut(
                self.bits.cast::<u8>(),
                (self.w * self.h * 4) as usize,
            );
            for px in bytes.chunks_exact_mut(4) {
                px[3] = 255;
            }
        }
    }
    pub fn present(&self, hwnd: HWND, x: i32, y: i32) -> Result<()> {
        unsafe {
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                hwnd,
                None,
                Some(&POINT { x, y }),
                Some(&SIZE {
                    cx: self.w,
                    cy: self.h,
                }),
                self.dc,
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
    pub fn capture(&self, path: &Path) -> std::io::Result<()> {
        let mut bytes = unsafe {
            std::slice::from_raw_parts(self.bits.cast::<u8>(), (self.w * self.h * 4) as usize)
        }
        .to_vec();
        for p in bytes.chunks_exact_mut(4) {
            p.swap(0, 2);
            if p[3] != 0 && p[3] != 255 {
                let a = p[3] as u16;
                for v in &mut p[..3] {
                    *v = ((*v as u16 * 255) / a).min(255) as u8;
                }
            }
        }
        image::save_buffer(
            path,
            &bytes,
            self.w as u32,
            self.h as u32,
            image::ColorType::Rgba8,
        )
        .map_err(std::io::Error::other)
    }
}
impl Paint {
    pub fn new() -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let dc = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                pixelFormat: pixel(),
                ..Default::default()
            })?;
            let brush = dc.CreateSolidColorBrush(&color(WHITE, 1.), None)?;
            Ok(Self {
                dc,
                dw,
                brush,
                optics: Default::default(),
                lenses: vec![],
                scratch: vec![],
                dpi: 1.,
                view: View::default(),
                dark: false,
                fonts: Default::default(),
                images: Default::default(),
                alpha: 1.,
                contrast: false,
                rtl: false,
            })
        }
    }
    pub fn insert(&mut self, key: &str, img: Pixels) -> Result<()> {
        if matches!(key, "wave" | "coast" | "custom") {
            let thumb = self.optics.change(&img);
            self.insert("$thumb", thumb)?;
        }
        unsafe {
            let b = self.dc.CreateBitmap(
                D2D_SIZE_U {
                    width: img.w,
                    height: img.h,
                },
                Some(img.bytes.as_ptr().cast()),
                img.w * 4,
                &D2D1_BITMAP_PROPERTIES {
                    pixelFormat: pixel(),
                    dpiX: 96.,
                    dpiY: 96.,
                },
            )?;
            self.images.insert(key.into(), b);
            Ok(())
        }
    }
    pub fn release(&mut self, key: &str) {
        self.images.remove(key);
    }
    pub fn begin(&mut self, w: i32, h: i32, scale: f32) -> Result<Frame> {
        unsafe {
            if w <= 0 || h <= 0 || i64::from(w) * i64::from(h) > 36_000_000 {
                return Err(E_INVALIDARG.into());
            }
            let mut bits = std::ptr::null_mut();
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let bmp = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            let old = SelectObject(dc, bmp);
            let f = Frame {
                dc,
                bmp,
                old,
                bits,
                w,
                h,
            };
            self.dc.BindDC(
                dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                },
            )?;
            self.dc.SetDpi(scale * 96., scale * 96.);
            self.dc
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.dc.BeginDraw();
            self.transform(1., 1., 0., 0.);
            self.dc.Clear(Some(&color(0, 0.)));
            self.alpha = 1.;
            self.dpi = scale;
            self.lenses.clear();
            Ok(f)
        }
    }
    pub fn transform(&self, x: f32, y: f32, tx: f32, ty: f32) {
        unsafe {
            self.dc
                .SetTransform(&windows::Foundation::Numerics::Matrix3x2 {
                    M11: x,
                    M22: y,
                    M31: tx,
                    M32: ty,
                    M12: 0.,
                    M21: 0.,
                })
        }
    }
    pub fn clip(&self, b: Box4) {
        unsafe {
            self.dc
                .PushAxisAlignedClip(&rect(b), D2D1_ANTIALIAS_MODE_ALIASED)
        }
    }
    pub fn unclip(&self) {
        unsafe { self.dc.PopAxisAlignedClip() }
    }
    pub fn end(&mut self, frame: &Frame) -> Result<()> {
        unsafe { self.dc.EndDraw(None, None)? };
        self.composite(frame);
        Ok(())
    }
    pub fn fill(&self, b: Box4, r: f32, c: u32, a: f32) {
        unsafe {
            self.brush.SetColor(&color(c, a * self.alpha));
            self.dc.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(b),
                    radiusX: r,
                    radiusY: r,
                },
                &self.brush,
            );
        }
    }
    pub fn image(&self, key: &str, b: Box4) -> bool {
        unsafe {
            if let Some(img) = self.images.get(key) {
                let size = img.GetSize();
                let ratio = (b[2] / size.width).max(b[3] / size.height);
                let dx = (size.width - b[2] / ratio).max(0.) / 2.;
                let dy = (size.height - b[3] / ratio).max(0.) / 2.;
                let src = rect([dx, dy, size.width - 2. * dx, size.height - 2. * dy]);
                self.dc.DrawBitmap(
                    img,
                    Some(&rect(b)),
                    self.alpha,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    Some(&src),
                );
                true
            } else {
                false
            }
        }
    }
    /// Draw a bitmap center-cropped cleanly inside a rounded rectangle.
    pub fn image_rounded(&self, key: &str, b: Box4, radius: f32) -> bool {
        unsafe {
            let Some(img) = self.images.get(key) else {
                return false;
            };
            let size = img.GetSize();
            if size.width <= 0. || size.height <= 0. || b[2] <= 0. || b[3] <= 0. {
                return false;
            }
            let scale = (b[2] / size.width).max(b[3] / size.height);
            let tx = b[0] + (b[2] - size.width * scale) * 0.5;
            let ty = b[1] + (b[3] - size.height * scale) * 0.5;
            let props = D2D1_BITMAP_BRUSH_PROPERTIES {
                extendModeX: D2D1_EXTEND_MODE_CLAMP,
                extendModeY: D2D1_EXTEND_MODE_CLAMP,
                interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            };
            let brush_props = D2D1_BRUSH_PROPERTIES {
                opacity: self.alpha,
                transform: windows::Foundation::Numerics::Matrix3x2 {
                    M11: scale,
                    M22: scale,
                    M31: tx,
                    M32: ty,
                    M12: 0.,
                    M21: 0.,
                },
            };
            let Ok(brush) = self
                .dc
                .CreateBitmapBrush(img, Some(&props), Some(&brush_props))
            else {
                return self.image(key, b);
            };
            let r = radius.min(b[2].min(b[3]) * 0.5);
            self.dc.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(b),
                    radiusX: r,
                    radiusY: r,
                },
                &brush,
            );
            true
        }
    }
    /// Draw a smooth circular progress arc using a polyline with round caps.
    pub fn arc(&self, cx: f32, cy: f32, r: f32, frac: f32, c: u32, a: f32, width: f32) {
        let f = frac.clamp(0., 1.);
        unsafe {
            self.brush.SetColor(&color(c, a * self.alpha));
            if f >= 0.999 {
                self.dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: windows::Foundation::Numerics::Vector2 { X: cx, Y: cy },
                        radiusX: r,
                        radiusY: r,
                    },
                    &self.brush,
                    width,
                    None,
                );
                return;
            }
            if f <= 0. {
                return;
            }
            let steps = ((f * 96.).ceil() as usize).max(2);
            let mut prev = windows::Foundation::Numerics::Vector2 { X: cx, Y: cy - r };
            for i in 1..=steps {
                let theta = f * std::f32::consts::TAU * (i as f32 / steps as f32);
                let next = windows::Foundation::Numerics::Vector2 {
                    X: cx + r * theta.sin(),
                    Y: cy - r * theta.cos(),
                };
                self.dc.DrawLine(prev, next, &self.brush, width, None);
                prev = next;
            }
            let cap = width * 0.5;
            for pt in [
                windows::Foundation::Numerics::Vector2 { X: cx, Y: cy - r },
                prev,
            ] {
                self.dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt,
                        radiusX: cap,
                        radiusY: cap,
                    },
                    &self.brush,
                );
            }
        }
    }
    /// Crisp Segoe Fluent Icons symbol centered inside `b`.
    pub fn symbol(&mut self, b: Box4, kind: i32, color: u32) {
        let (glyph, ratio) = match kind {
            0 => ("\u{e701}", 0.50),  // Wi-Fi
            1 => ("\u{e702}", 0.48),  // Bluetooth
            2 => ("\u{e709}", 0.48),  // Airplane
            3 => ("\u{e708}", 0.48),  // Focus moon
            4 => ("\u{e765}", 0.46),  // Keyboard
            5 => ("\u{e7c4}", 0.48),  // Screen Mirroring
            6 => ("\u{e706}", 0.56),  // Display brightness
            10 => ("\u{e892}", 0.46), // Previous
            11 => ("\u{e769}", 0.48), // Pause
            12 => ("\u{e893}", 0.46), // Next
            13 => ("\u{e768}", 0.48), // Play
            14 => ("\u{e9d9}", 0.52), // Live
            15 => ("\u{e9e9}", 0.50), // Controls
            16 => ("\u{f0e2}", 0.48), // Apps grid
            17 => ("\u{ec15}", 0.46), // Audio output / cast
            18 => ("\u{e83f}", 0.48), // Battery
            19 => ("\u{e790}", 0.46), // Customize palette
            20 => ("\u{e710}", 0.44), // + Timer
            21 => ("\u{e708}", 0.44), // Focus 25m
            22 => ("\u{e896}", 0.44), // Download
            23 => ("\u{e7c8}", 0.44), // Record
            24 => ("\u{e916}", 0.50), // Timer stopwatch
            25 => ("\u{e81e}", 0.52), // Liquid Glass layers
            26 => ("\u{e90e}", 0.52), // Dock
            27 => ("\u{f246}", 0.52), // Desktop widgets
            28 => ("\u{e776}", 0.52), // Accessibility / Reduce motion
            29 => ("\u{e711}", 0.40), // Close / Cancel
            30 => ("\u{e8b7}", 0.48), // Folder
            31 => ("\u{e721}", 0.48), // Search
            32 => ("\u{e712}", 0.50), // More (...)
            33 => ("\u{ea18}", 0.52), // Privacy shield
            34 => ("\u{e793}", 0.50), // Light/Dark appearance
            35 => ("\u{ec4f}", 0.50), // Music note
            36 => ("\u{e713}", 0.50), // Settings gear
            37 => ("\u{e7f4}", 0.48), // Monitor / Project
            38 => ("\u{e706}", 0.62), // Sun
            39 => ("\u{e753}", 0.62), // Cloud
            _ => return,
        };
        let size = (b[2].min(b[3]) * ratio).clamp(10., 28.);
        self.typeface(b, glyph, size, color, true, 400);
    }
    pub fn text(&mut self, b: Box4, s: &str, size: f32, c: u32, center: bool) {
        self.typeface(b, s, size, c, center, if size >= 16. { 600 } else { 400 })
    }
    pub fn typeface(&mut self, b: Box4, s: &str, size: f32, c: u32, center: bool, weight: i32) {
        if b[2] <= 0. || b[3] <= 0. || s.is_empty() {
            return;
        }
        let symbol = s
            .chars()
            .next()
            .is_some_and(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
        let optical = if symbol {
            0
        } else if size >= 20. {
            2
        } else if size <= 11.5 {
            1
        } else {
            3
        };
        let key = (size.to_bits(), center, optical, weight);
        unsafe {
            if !self.fonts.contains_key(&key) {
                let family = match optical {
                    0 => w!("Segoe Fluent Icons"),
                    1 => w!("Segoe UI Variable Small"),
                    2 => w!("Segoe UI Variable Display"),
                    _ => w!("Segoe UI Variable Text"),
                };
                let Ok(font) = self.dw.CreateTextFormat(
                    family,
                    None,
                    DWRITE_FONT_WEIGHT(weight),
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    w!(""),
                ) else {
                    return;
                };
                let _ = font.SetTextAlignment(if center {
                    DWRITE_TEXT_ALIGNMENT_CENTER
                } else {
                    DWRITE_TEXT_ALIGNMENT_LEADING
                });
                let _ = font.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                let _ = font.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                self.fonts.insert(key, font);
            }
            let font = &self.fonts[&key];
            let _ = font.SetReadingDirection(if self.rtl && !symbol {
                DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
            } else {
                DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
            });
            self.brush
                .SetColor(&color(if self.contrast { WHITE } else { c }, self.alpha));
            self.dc.DrawText(
                &s.encode_utf16().collect::<Vec<_>>(),
                font,
                &rect(b),
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

impl Pixels {
    /// Extract a shell icon on a COM worker, using a PIDL rather than launching the item.
    pub fn shell(path: &str) -> Option<Self> {
        use windows::Win32::{
            Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES, System::Com::CoTaskMemFree,
            UI::Shell::*,
        };
        unsafe {
            let mut id = std::ptr::null_mut();
            SHParseDisplayName(&HSTRING::from(path), None, &mut id, 0, None).ok()?;
            let mut item = SHFILEINFOW::default();
            let found = SHGetFileInfoW(
                PCWSTR(id.cast()),
                FILE_FLAGS_AND_ATTRIBUTES(0),
                Some(&mut item),
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_PIDL | SHGFI_ICON | SHGFI_LARGEICON,
            );
            CoTaskMemFree(Some(id.cast()));
            if found == 0 {
                return None;
            }
            let mut bits = std::ptr::null_mut();
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: 48,
                    biHeight: -48,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let result = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)
                .ok()
                .and_then(|bmp| {
                    let dc = CreateCompatibleDC(None);
                    let old = SelectObject(dc, bmp);
                    let frame = Frame {
                        dc,
                        bmp,
                        old,
                        bits,
                        w: 48,
                        h: 48,
                    };
                    DrawIconEx(frame.dc, 0, 0, item.hIcon, 48, 48, 0, None, DI_NORMAL).ok()?;
                    let _ = GdiFlush();
                    let bytes =
                        std::slice::from_raw_parts(frame.bits.cast::<u8>(), 48 * 48 * 4).to_vec();
                    bytes.chunks_exact(4).any(|p| p[3] != 0).then_some(Self {
                        w: 48,
                        h: 48,
                        bytes,
                    })
                });
            let _ = DestroyIcon(item.hIcon);
            result
        }
    }
}
