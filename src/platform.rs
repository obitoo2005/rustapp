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
pub fn windows_dark() -> bool {
    use windows::UI::ViewManagement::{UIColorType, UISettings};
    UISettings::new()
        .and_then(|s| s.GetColorValue(UIColorType::Background))
        .is_ok_and(|c| u32::from(c.R) * 299 + u32::from(c.G) * 587 + u32::from(c.B) * 114 < 128000)
}
pub const CANCEL_PRESS: u32 = WM_APP + 26;
pub const APPEARANCE: u32 = WM_APP + 25;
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
            WM_CAPTURECHANGED | WM_CANCELMODE => CANCEL_PRESS,
            WM_THEMECHANGED | WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => APPEARANCE,
            WM_DISPLAYCHANGE | WM_DPICHANGED => SCREEN,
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
pub(crate) unsafe extern "system" fn settings_handler(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    unsafe {
        if let Some(result) = crate::settings::paint_message(h, msg, w, l) {
            return result;
        }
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
pub fn create() -> Result<[HWND; 6]> {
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
        let mut h = [HWND(0); 6];
        for (i, title) in [
            "Island Desktop",
            "Island Dock",
            "Dynamic Island",
            "Island Preview",
            "Island Widgets",
            "Quick Controls",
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
pub fn destroy(h: &[HWND; 6]) {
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

pub fn paste(h: HWND) -> Option<String> {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    unsafe {
        OpenClipboard(h).ok()?;
        let result = (|| {
            let mem = HGLOBAL(GetClipboardData(13).ok()?.0 as *mut _);
            let count = (GlobalSize(mem) / 2).min(2048);
            let data = GlobalLock(mem);
            if data.is_null() {
                return None;
            }
            let text = std::slice::from_raw_parts(data.cast::<u16>(), count);
            let n = text.iter().position(|n| *n == 0).unwrap_or(count);
            let s = String::from_utf16_lossy(&text[..n]);
            let _ = GlobalUnlock(mem);
            Some(s)
        })();
        let _ = CloseClipboard();
        result
    }
}

use windows::Win32::Graphics::Dwm::*;
pub struct Preview {
    h: HWND,
    thumb: isize,
}
impl Preview {
    pub fn new(src: HWND, x: i32, bottom: i32, screen: RECT, scale: f32) -> Option<Self> {
        unsafe {
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Window preview"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                None,
                None,
            );
            if h.0 == 0 {
                return None;
            }
            let Ok(thumb) = DwmRegisterThumbnail(h, src) else {
                let _ = DestroyWindow(h);
                return None;
            };
            let view = Self { h, thumb };
            let size = DwmQueryThumbnailSourceSize(thumb).ok()?;
            if size.cx <= 0 || size.cy <= 0 {
                return None;
            }
            let factor = (260. * scale / size.cx as f32)
                .min(165. * scale / size.cy as f32)
                .min(1.);
            let w = (size.cx as f32 * factor) as i32;
            let height = (size.cy as f32 * factor) as i32;
            let x = (x - w / 2).clamp(screen.left, (screen.right - w).max(screen.left));
            let props = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY,
                rcDestination: RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: height,
                },
                opacity: 255,
                fVisible: TRUE,
                ..Default::default()
            };
            DwmUpdateThumbnailProperties(thumb, &props).ok()?;
            SetWindowPos(
                h,
                HWND_TOPMOST,
                x,
                bottom - height - 8,
                w,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
            .ok()?;
            Some(view)
        }
    }
}
impl Drop for Preview {
    fn drop(&mut self) {
        unsafe {
            let _ = DwmUnregisterThumbnail(self.thumb);
            let _ = DestroyWindow(self.h);
        }
    }
}

// One-shot frame deadlines share the UI message queue. No timer thread and no
// global timer resolution change. Missed frames advance time, never queue work.
pub struct FrameClock {
    timer: Option<HANDLE>,
    deadline: std::time::Instant,
}
impl FrameClock {
    pub fn new() -> Self {
        use windows::Win32::System::Threading::*;
        let timer = unsafe {
            CreateWaitableTimerExW(
                None,
                PCWSTR::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS.0,
            )
        }
        .ok();
        Self {
            timer,
            deadline: std::time::Instant::now(),
        }
    }
    pub fn start(&mut self) {
        self.deadline = std::time::Instant::now()
    }
    pub fn due(&mut self, fps: u32) -> bool {
        use std::time::{Duration, Instant};
        use windows::Win32::System::Threading::SetWaitableTimer;
        let now = Instant::now();
        if now < self.deadline {
            let remaining = self.deadline - now;
            let relative = -((remaining.as_nanos() / 100).max(1) as i64);
            let timer = self.timer.filter(|h| unsafe {
                SetWaitableTimer(*h, &relative, 0, None, None, false).is_ok()
            });
            let timeout = (remaining.as_millis() as u32) + 1;
            let result = unsafe {
                MsgWaitForMultipleObjectsEx(
                    Some(timer.as_slice()),
                    timeout,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                )
            };
            if result.0 == WAIT_OBJECT_0.0 + timer.is_some() as u32 {
                return false;
            }
        }
        let step = Duration::from_secs_f64(1. / fps as f64);
        self.deadline += step;
        let now = Instant::now();
        if self.deadline < now {
            self.deadline = now + step
        }
        true
    }
}
impl Drop for FrameClock {
    fn drop(&mut self) {
        if let Some(h) = self.timer.take() {
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}
