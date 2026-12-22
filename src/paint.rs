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
    fonts: HashMap<(u32, bool, bool, i32), IDWriteTextFormat>,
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
    /// Capture the client and child controls of our own Settings dialog.
    pub fn print_client(&mut self, h: HWND) {
        unsafe {
            SendMessageW(
                h,
                WM_PRINT,
                WPARAM(self.dc.0 as usize),
                LPARAM((PRF_CLIENT | PRF_ERASEBKGND | PRF_CHILDREN) as isize),
            );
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
    pub fn text(&mut self, b: Box4, s: &str, size: f32, c: u32, center: bool) {
        self.typeface(b, s, size, c, center, if size >= 18. { 600 } else { 400 })
    }
    pub fn typeface(&mut self, b: Box4, s: &str, size: f32, c: u32, center: bool, weight: i32) {
        if b[2] <= 0. || b[3] <= 0. || s.is_empty() {
            return;
        }
        let symbol = s
            .chars()
            .next()
            .is_some_and(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
        let key = (size.to_bits(), center, symbol, weight);
        unsafe {
            if !self.fonts.contains_key(&key) {
                let family = if symbol {
                    w!("Segoe Fluent Icons")
                } else {
                    w!("Segoe UI Variable Text")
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
