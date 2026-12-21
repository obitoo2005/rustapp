use crate::{
    settings::{COMMAND, CONFIG},
    ui::*,
};
use island::recovery::*;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, RemoteDesktop::*},
        UI::{
            Accessibility::HIGHCONTRASTW, HiDpi::*, Input::KeyboardAndMouse::*,
            WindowsAndMessaging::*,
        },
    },
    core::*,
};
pub const QUIT: u32 = WM_APP + 20;
pub const SCREEN: u32 = WM_APP + 21;
pub const LOCK: u32 = WM_APP + 22;
pub const RESTART: u32 = WM_APP + 23;
pub const REPOSITION: u32 = WM_APP + 24;
static TASKBAR: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn handler(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let event = match msg {
            WM_CLOSE => QUIT,
            WM_DISPLAYCHANGE => SCREEN,
            WM_WTSSESSION_CHANGE => LOCK,
            CALLBACK if w.0 == 1 => REPOSITION,
            WM_QUERYENDSESSION => {
                let _ = PostMessageW(h, RESTORE, w, l);
                return LRESULT(1);
            }
            m if m != 0 && m == TASKBAR.load(Ordering::Relaxed) => RESTART,
            _ => return DefWindowProcW(h, msg, w, l),
        };
        let _ = PostMessageW(h, event, w, l);
        LRESULT(0)
    }
}
unsafe extern "system" fn settings_handler(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => {
                let _ = PostMessageW(h, COMMAND, w, l);
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = ShowWindow(h, SW_HIDE);
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, w, l),
        }
    }
}
pub fn create() -> Result<[HWND; 5]> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        TASKBAR.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        let mut class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(handler),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_win32());
        }
        class.lpszClassName = CONFIG;
        class.lpfnWndProc = Some(settings_handler);
        class.hbrBackground = HBRUSH(COLOR_BTNFACE.0 as isize + 1);
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_win32());
        }
        let mut h = [HWND(0); 5];
        for (i, title) in [
            "Island Desktop",
            "Island Dock",
            "Dynamic Island",
            "Island Preview",
            "Island Widgets",
        ]
        .iter()
        .enumerate()
        {
            let ex = WS_EX_LAYERED
                | if i == BACK {
                    WS_EX_APPWINDOW
                } else {
                    WS_EX_TOOLWINDOW
                };
            h[i] = CreateWindowExW(
                ex,
                CLASS,
                &HSTRING::from(*title),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                instance,
                None,
            );
            if h[i].0 == 0 {
                return Err(Error::from_win32());
            }
        }
        WTSRegisterSessionNotification(h[0], NOTIFY_FOR_THIS_SESSION)?;
        let _ = RegisterHotKey(h[0], 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'I' as u32);
        let _ = RegisterHotKey(h[0], 3, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'J' as u32);
        let _ = RegisterHotKey(h[0], 4, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'K' as u32);
        Ok(h)
    }
}
pub fn destroy(h: &[HWND; 5]) {
    unsafe {
        let _ = WTSUnRegisterSessionNotification(h[0]);
        for i in 1..=4 {
            let _ = UnregisterHotKey(h[0], i);
        }
        for hwnd in h {
            let _ = DestroyWindow(*hwnd);
        }
    }
}
#[derive(Default, Clone, Copy)]
pub struct Screen {
    pub bounds: RECT,
    pub work: RECT,
    pub scale: f32,
}
pub fn display(index: u32) -> Screen {
    unsafe {
        unsafe extern "system" fn get(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
            unsafe {
                let screens = &mut *(data.0 as *mut Vec<Screen>);
                let mut info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(m, &mut info).as_bool() {
                    let mut dpi = 96;
                    let mut vertical = 96;
                    let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical);
                    let s = Screen {
                        bounds: info.rcMonitor,
                        work: info.rcWork,
                        scale: dpi as f32 / 96.,
                    };
                    if info.dwFlags & 1 != 0 {
                        screens.insert(0, s)
                    } else {
                        screens.push(s)
                    }
                }
                TRUE
            }
        }
        let mut screens: Vec<Screen> = vec![];
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(get),
            LPARAM((&mut screens as *mut Vec<Screen>) as isize),
        );
        screens
            .get(index as usize)
            .or_else(|| screens.first())
            .copied()
            .unwrap_or(Screen {
                scale: 1.,
                ..Default::default()
            })
    }
}
pub fn rect(h: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
    }
    r
}
pub fn cursor() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}
pub fn inside(r: RECT, p: POINT) -> bool {
    p.x >= r.left && p.y >= r.top && p.x < r.right && p.y < r.bottom
}
pub fn show(h: HWND, value: bool) {
    unsafe {
        let _ = ShowWindow(h, if value { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}
pub fn foreground(h: HWND) {
    unsafe {
        let _ = SetForegroundWindow(h);
        SetFocus(h);
    }
}
pub fn popup(h: HWND, items: &[String]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for (i, label) in items.iter().enumerate() {
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                i + 1,
                &HSTRING::from(label.replace('&', "&&")),
            );
        }
        let p = cursor();
        let _ = SetForegroundWindow(h);
        let selected =
            TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, h, None).0;
        let _ = DestroyMenu(menu);
        (selected as usize).checked_sub(1)
    }
}
pub fn motion_disabled() -> bool {
    unsafe {
        let mut enabled = TRUE;
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut enabled as *mut BOOL).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        !enabled.as_bool()
    }
}
pub fn high_contrast() -> bool {
    unsafe {
        let size = size_of::<HIGHCONTRASTW>() as u32;
        let mut high = HIGHCONTRASTW {
            cbSize: size,
            ..Default::default()
        };
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            size,
            Some((&mut high as *mut HIGHCONTRASTW).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        high.dwFlags.0 & 1 != 0
    }
}
