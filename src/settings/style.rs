//! Keep the native edit fields, list box, buttons and dialog navigation. Draw
//! their surfaces with the same Direct2D and DirectWrite resources as the Island.
use super::*;
use island::paint::{Component, Paint, WHITE};
use std::cell::RefCell;
use windows::Win32::{
    Graphics::Dwm::*,
    UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED, ODT_LISTBOX},
};

thread_local! {
    static RENDERER:RefCell<Option<Paint>>=RefCell::new(Paint::new().ok());
}

pub(super) fn init(h: HWND, scale: f32) {
    unsafe {
        SetWindowLongPtrW(h, GWLP_USERDATA, ((scale * 1000.).round() as isize) << 2);
    }
}

pub(super) fn theme(h: HWND, dark: bool, contrast: bool) {
    unsafe {
        let state = GetWindowLongPtrW(h, GWLP_USERDATA);
        let mode = isize::from(dark || contrast) | (isize::from(contrast) << 1);
        if state & 3 == mode {
            return;
        }
        SetWindowLongPtrW(h, GWLP_USERDATA, (state & !3) | mode);
        let enabled = i32::from(dark || contrast);
        let _ = DwmSetWindowAttribute(
            h,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&enabled as *const i32).cast(),
            4,
        );
        let _ = RedrawWindow(h, None, None, RDW_ALLCHILDREN | RDW_ERASE | RDW_INVALIDATE);
    }
}

struct Palette {
    scale: f32,
    dark: bool,
    contrast: bool,
    bg: u32,
    field: u32,
    ink: u32,
}
impl Palette {
    fn new(state: isize) -> Self {
        let dark = state & 1 != 0;
        let contrast = state & 2 != 0;
        Self {
            scale: ((state >> 2) as f32 / 1000.).max(0.25),
            dark,
            contrast,
            bg: if contrast {
                0
            } else if dark {
                0x171e2c
            } else {
                0xe8ecf5
            },
            field: if contrast {
                0
            } else if dark {
                0x2a3243
            } else {
                0xfcfcff
            },
            ink: if dark { WHITE } else { 0x10121a },
        }
    }
    fn draw(&self, dc: HDC, rect: RECT, render: impl FnOnce(&mut Paint, f32, f32)) -> bool {
        RENDERER.with(|slot| {
            let Ok(mut slot) = slot.try_borrow_mut() else {
                return false;
            };
            let Some(p) = slot.as_mut() else {
                return false;
            };
            let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
            let Ok(frame) = p.begin(w, h, self.scale) else {
                return false;
            };
            p.dark = self.dark;
            p.contrast = self.contrast;
            render(p, w as f32 / self.scale, h as f32 / self.scale);
            p.end(&frame).is_ok() && frame.blit(dc, rect.left, rect.top).is_ok()
        })
    }
    fn item(&self, d: &DRAWITEMSTRUCT) -> bool {
        let selected = d.itemState.0 & ODS_SELECTED.0 != 0;
        let focus = d.itemState.0 & ODS_FOCUS.0 != 0;
        let list = d.CtlType == ODT_LISTBOX;
        let name = if list {
            if d.itemID == u32::MAX {
                return false;
            }
            let i = WPARAM(d.itemID as usize);
            unsafe {
                let len = SendMessageW(d.hwndItem, LB_GETTEXTLEN, i, LPARAM(0)).0;
                if !(0..=512).contains(&len) {
                    return false;
                }
                let mut chars = vec![0u16; len as usize + 1];
                SendMessageW(
                    d.hwndItem,
                    LB_GETTEXT,
                    i,
                    LPARAM(chars.as_mut_ptr() as isize),
                );
                String::from_utf16_lossy(&chars[..len as usize])
            }
        } else {
            text(d.hwndItem)
        };
        self.draw(d.hDC, d.rcItem, |p, w, h| {
            p.fill(
                [0., 0., w, h],
                0.,
                if list { self.field } else { self.bg },
                1.,
            );
            let b = [3., 3., w - 6., h - 6.];
            if list {
                let (group, title) = name.split_once("  /  ").unwrap_or(("", &name));
                if selected {
                    p.fill(b, 12., 0x007aff, if self.dark { 0.42 } else { 0.15 });
                }
                let (kind, c) = match group {
                    "Display" => (25, 0x007aff),
                    "Motion" => (28, 0x7650da),
                    "Privacy" => (15, 0x217a65),
                    "Desktop" => (27, 0x23a767),
                    "Bars" => (26, 0x9b40cd),
                    "Apps" => (16, 0xf18b00),
                    _ => (14, 0x007aff),
                };
                let icon = [11., (h - 28.) * 0.5, 28., 28.];
                p.fill(icon, 7., c, 1.);
                p.symbol(icon, kind, WHITE);
                p.typeface([49., 2., w - 56., 17.], group, 12., self.ink, false, 400);
                p.typeface([49., 17., w - 56., 23.], title, 16., self.ink, false, 600);
            } else {
                let primary = matches!(d.CtlID, 10 | 23);
                p.component(
                    b,
                    if primary {
                        Component::Primary
                    } else {
                        Component::Neutral
                    },
                    self.dark,
                );
                if selected {
                    p.fill(b, 21., 0, 0.18);
                }
                p.typeface(
                    b,
                    &name,
                    16.,
                    if primary { WHITE } else { self.ink },
                    true,
                    500,
                );
            }
            if focus || (selected && self.contrast) {
                p.rim(b, if list { 12. } else { 21. }, self.ink, 1., 2.);
            }
        })
    }
}

fn rgb(c: u32) -> COLORREF {
    COLORREF(c.swap_bytes() >> 8)
}

// Only called by the Settings window procedure with the original Win32 parameters.
pub(crate) unsafe fn paint_message(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    unsafe {
        let state = GetWindowLongPtrW(h, GWLP_USERDATA);
        if state == 0 {
            return None;
        }
        let theme = Palette::new(state);
        let dc = HDC(w.0 as isize);
        match msg {
            WM_ERASEBKGND => {
                let mut r = RECT::default();
                GetClientRect(h, &mut r).ok()?;
                theme
                    .draw(dc, r, |p, width, height| {
                        p.fill([0., 0., width, height], 0., theme.bg, 1.);
                        for b in [
                            [372., 21., 363., 43.],
                            [337., 124., 398., 44.],
                            [19., 80., 298., 418.],
                        ] {
                            p.fill(b, 18., theme.field, 1.);
                            p.rim(b, 18., WHITE, if theme.contrast { 1. } else { 0.5 }, 1.2);
                        }
                    })
                    .then_some(LRESULT(1))
            }
            WM_DRAWITEM if l.0 != 0 => theme
                .item(&*(l.0 as *const DRAWITEMSTRUCT))
                .then_some(LRESULT(1)),
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                let bg = rgb(if msg == WM_CTLCOLORSTATIC {
                    theme.bg
                } else {
                    theme.field
                });
                SetBkColor(dc, bg);
                SetTextColor(dc, rgb(theme.ink));
                SetDCBrushColor(dc, bg);
                Some(LRESULT(GetStockObject(DC_BRUSH).0))
            }
            _ => None,
        }
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.h);
            for font in self.fonts {
                let _ = DeleteObject(font);
            }
        }
    }
}
