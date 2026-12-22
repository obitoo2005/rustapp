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

pub(super) fn theme(h: HWND, list: HWND, dark: bool, contrast: bool) {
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
        // Apply dark/light Explorer scrollbar theme to the listbox via uxtheme.dll.
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        if let Ok(ux) = LoadLibraryW(w!("uxtheme.dll"))
            && let Some(addr) = GetProcAddress(ux, s!("SetWindowTheme"))
        {
            let set_theme: unsafe extern "system" fn(HWND, PCWSTR, PCWSTR) -> HRESULT =
                std::mem::transmute(addr);
            let name = if dark || contrast {
                w!("DarkMode_Explorer")
            } else {
                w!("Explorer")
            };
            let _ = set_theme(list, name, PCWSTR::null());
        }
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
    soft: u32,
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
                0x161a24
            } else {
                0xf0f2f7
            },
            field: if contrast {
                0
            } else if dark {
                0x212635
            } else {
                0xffffff
            },
            ink: if dark { WHITE } else { 0x12141c },
            soft: if dark { 0x9aa3b5 } else { 0x5c6270 },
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
            let b = [2., 2., w - 4., h - 4.];
            if list {
                let (group, title) = name.split_once("  /  ").unwrap_or(("", &name));
                if selected {
                    p.fill(b, 8., 0x0a84ff, if self.dark { 0.34 } else { 0.14 });
                }
                let (kind, c) = match group {
                    "Display" => (25, 0x0a84ff),
                    "Motion" => (28, 0x7650da),
                    "Privacy" => (33, 0x248a68),
                    "Desktop" => (27, 0x26a269),
                    "Bars" => (26, 0x9b40cd),
                    "Apps" => (16, 0xf18b00),
                    _ => (14, 0x0a84ff),
                };
                let icon = [9., (h - 24.) * 0.5, 24., 24.];
                p.fill(icon, 6., c, 1.);
                p.symbol(icon, kind, WHITE);
                p.typeface([41., 3., w - 48., 14.], group, 10., self.soft, false, 500);
                p.typeface([41., 16., w - 48., 20.], title, 12.5, self.ink, false, 600);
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
                    p.fill(b, b[3] * 0.5, 0, 0.15);
                }
                p.typeface(
                    b,
                    &name,
                    12.5,
                    if primary { WHITE } else { self.ink },
                    true,
                    500,
                );
            }
            if focus || (selected && self.contrast) {
                p.rim(b, if list { 8. } else { b[3] * 0.5 }, self.ink, 0.85, 1.5);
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
                            [378., 16., 322., 34.],
                            [304., 92., 396., 34.],
                            [18., 62., 266., 380.],
                        ] {
                            let r = if b[3] > 60. { 12. } else { 10. };
                            p.fill(b, r, theme.field, 1.);
                            p.rim(
                                [b[0] + 0.4, b[1] + 0.4, b[2] - 0.8, b[3] - 0.8],
                                r - 0.4,
                                if theme.dark || theme.contrast {
                                    WHITE
                                } else {
                                    0x161926
                                },
                                if theme.contrast {
                                    0.95
                                } else if theme.dark {
                                    0.14
                                } else {
                                    0.12
                                },
                                0.75,
                            );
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
