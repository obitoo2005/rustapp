use crate::{bundle, home, read, save};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    process::{Child, Command},
    time::Duration,
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Threading::*},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

pub const CLASS: PCWSTR = w!("IslandDesktop.1");
pub const CALLBACK: u32 = WM_APP + 9;
pub const RESTORE: u32 = WM_APP + 10;
pub const RESET: u32 = WM_APP + 11;
const JOURNAL: &str = "recovery.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Change {
    Taskbar {
        before: bool,
        applied: bool,
    },
    Picture {
        screen: String,
        before: String,
        applied: String,
    },
    Bar {
        edge: u32,
    },
    Shortcut {
        key: u32,
    },
}
#[derive(Serialize, Deserialize)]
struct Journal {
    version: u8,
    owner: u32,
    steps: Vec<Change>,
}

pub trait Desktop {
    fn apply(&mut self, step: &Change, undo: bool) -> Result<()>;
}
pub fn rollback(d: &mut impl Desktop, steps: &[Change]) -> Result<()> {
    let mut result = Ok(());
    for step in steps.iter().rev() {
        if let Err(e) = d.apply(step, true) {
            result = Err(e)
        }
    }
    result
}
pub fn transact(
    d: &mut impl Desktop,
    steps: Vec<Change>,
    mut record: impl FnMut(&[Change]) -> Result<()>,
) -> Result<()> {
    for (i, step) in steps.iter().enumerate() {
        record(&steps[..=i])?;
        d.apply(step, false)?;
    }
    Ok(())
}

pub struct Shell {
    pub bars: [HWND; 2],
    pub screen: RECT,
    pub heights: [i32; 2],
}
fn appbar(hwnd: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: CALLBACK,
        ..Default::default()
    }
}
fn wallpaper() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}
fn owned(p: PWSTR) -> Result<String> {
    unsafe {
        let v = p.to_string().map_err(|_| Error::from(E_FAIL));
        CoTaskMemFree(Some(p.as_ptr().cast()));
        v
    }
}
fn autohide() -> bool {
    unsafe {
        SHAppBarMessage(ABM_GETSTATE, &mut appbar(HWND::default())) & ABS_AUTOHIDE as usize != 0
    }
}
impl Shell {
    pub fn reserve(&self, i: usize) -> Result<RECT> {
        unsafe {
            let mut b = appbar(self.bars[i]);
            b.uEdge = [ABE_TOP, ABE_BOTTOM][i];
            b.rc = self.screen;
            let h = self.heights[i];
            for code in [ABM_QUERYPOS, ABM_SETPOS] {
                if i == 0 {
                    b.rc.bottom = b.rc.top + h
                } else {
                    b.rc.top = b.rc.bottom - h
                }
                if SHAppBarMessage(code, &mut b) == 0 {
                    return Err(E_FAIL.into());
                }
            }
            if b.rc.bottom <= b.rc.top || b.rc.right <= b.rc.left {
                return Err(E_FAIL.into());
            }
            Ok(b.rc)
        }
    }
    pub fn plan(&self, picture: Option<&str>, hide: bool, key: u32) -> Result<Vec<Change>> {
        let mut v = vec![
            Change::Shortcut { key },
            Change::Bar { edge: ABE_TOP },
            Change::Bar { edge: ABE_BOTTOM },
        ];
        if hide && !autohide() {
            v.push(Change::Taskbar {
                before: false,
                applied: true,
            })
        }
        if let Some(file) = picture {
            unsafe {
                let wall = wallpaper()?;
                // Do not disturb slideshows, remote sessions or solid-colour desktops.
                if wall.GetStatus()?.0 & (DSS_SLIDESHOW.0 | DSS_DISABLED_BY_REMOTE_SESSION.0) == 0 {
                    for i in 0..wall.GetMonitorDevicePathCount()? {
                        let screen = owned(wall.GetMonitorDevicePathAt(i)?)?;
                        let id = HSTRING::from(&screen);
                        let r = wall.GetMonitorRECT(&id)?;
                        if r.left == self.screen.left && r.top == self.screen.top {
                            let before = owned(wall.GetWallpaper(&id)?)?;
                            if !before.is_empty()
                                && before != file
                                && std::path::Path::new(&before).is_file()
                            {
                                v.push(Change::Picture {
                                    screen,
                                    before,
                                    applied: file.into(),
                                });
                            }
                        }
                    }
                }
            }
        }
        Ok(v)
    }
    pub fn activate(&mut self, steps: Vec<Change>) -> Result<Child> {
        if home().join(JOURNAL).exists() {
            return Err(E_FAIL.into());
        }
        let pid = std::process::id();
        let persist = |steps: &[Change]| {
            save(
                JOURNAL,
                &Journal {
                    version: 1,
                    owner: pid,
                    steps: steps.to_vec(),
                },
            )
            .map_err(|_| Error::from(E_FAIL))
        };
        persist(&[])?;
        let mut guard = Command::new(bundle().join("restore.exe"))
            .arg("--watch")
            .arg(pid.to_string())
            .spawn()
            .map_err(|_| Error::from(E_FAIL))?;
        let ready = home().join(format!("watch-{pid}"));
        for _ in 0..100 {
            if ready.exists() {
                let _ = fs::remove_file(&ready);
                break;
            }
            if guard.try_wait().ok().flatten().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        if !home().join(format!("alive-{pid}")).exists() || guard.try_wait().ok() != Some(None) {
            return Err(E_FAIL.into());
        }
        transact(self, steps, persist)?;
        Ok(guard)
    }
    pub fn restore(&mut self) -> Result<()> {
        let path = home().join(JOURNAL);
        if !path.exists() {
            return Ok(());
        }
        let j = read::<Journal>(JOURNAL)
            .filter(|j| j.version == 1)
            .ok_or_else(|| Error::from(E_FAIL))?;
        rollback(self, &j.steps)?;
        if let Err(e) = fs::remove_file(path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err(E_FAIL.into());
        }
        Ok(())
    }
}
impl Desktop for Shell {
    fn apply(&mut self, step: &Change, undo: bool) -> Result<()> {
        unsafe {
            match step {
                Change::Shortcut { key } if !self.bars[0].is_invalid() => {
                    if undo {
                        let _ = UnregisterHotKey(self.bars[0], 1);
                    } else {
                        RegisterHotKey(
                            self.bars[0],
                            1,
                            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                            *key,
                        )?;
                    }
                }
                Change::Bar { edge } => {
                    let i = usize::from(*edge == ABE_BOTTOM);
                    if !self.bars[i].is_invalid() {
                        let mut b = appbar(self.bars[i]);
                        if undo {
                            SHAppBarMessage(ABM_REMOVE, &mut b);
                        } else if SHAppBarMessage(ABM_NEW, &mut b) == 0 {
                            return Err(E_FAIL.into());
                        } else {
                            self.reserve(i)?;
                        }
                    }
                }
                Change::Taskbar { before, applied } => {
                    let (from, to) = if undo {
                        (*applied, *before)
                    } else {
                        (*before, *applied)
                    };
                    let mut b = appbar(HWND::default());
                    let bits = SHAppBarMessage(ABM_GETSTATE, &mut b);
                    if autohide() == from {
                        b.lParam =
                            LPARAM(((bits & !(ABS_AUTOHIDE as usize)) | usize::from(to)) as isize);
                        SHAppBarMessage(ABM_SETSTATE, &mut b);
                        if autohide() != to {
                            return Err(E_FAIL.into());
                        }
                    }
                }
                Change::Picture {
                    screen,
                    before,
                    applied,
                } => {
                    let w = wallpaper()?;
                    let id = HSTRING::from(screen);
                    let (from, to) = if undo {
                        (applied, before)
                    } else {
                        (before, applied)
                    };
                    if owned(w.GetWallpaper(&id)?)?.eq_ignore_ascii_case(from) {
                        w.SetWallpaper(&id, &HSTRING::from(to))?;
                    }
                }
                _ => {}
            }
            Ok(())
        }
    }
}
pub fn failed() -> u8 {
    read("failures.json").unwrap_or(0)
}
pub fn mark_failure() {
    let _ = save("failures.json", &failed().saturating_add(1));
}
pub fn recover() -> Result<()> {
    Shell {
        bars: Default::default(),
        screen: RECT::default(),
        heights: [0, 0],
    }
    .restore()
}
pub fn primary() -> HWND {
    unsafe { FindWindowW(CLASS, w!("Island Desktop")) }
}
pub fn watchdog(pid: u32) -> Result<()> {
    unsafe {
        let hwnd = primary();
        let mut actual = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut actual));
        if actual != pid || pid == 0 {
            return Err(E_FAIL.into());
        }
        let process = OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        )?;
        let mut buf = [0u16; 32768];
        let mut len = buf.len() as u32;
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )?;
        let exe = std::path::PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
        if exe != bundle().join("island.exe") {
            return Err(E_FAIL.into());
        }
        let alive = home().join(format!("alive-{pid}"));
        fs::write(&alive, []).map_err(|_| Error::from(E_FAIL))?;
        fs::write(home().join(format!("watch-{pid}")), []).map_err(|_| Error::from(E_FAIL))?;
        let mut strikes = 0;
        while WaitForSingleObject(process, 800) == WAIT_TIMEOUT {
            if !home().join(JOURNAL).exists() {
                break;
            }
            if SendMessageTimeoutW(
                hwnd,
                WM_NULL,
                WPARAM(0),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                3000,
                None,
            )
            .0 == 0
            {
                strikes += 1;
                if strikes >= 4 {
                    // The open handle pins the specific, path-verified Island instance.
                    TerminateProcess(process, 1)?;
                    WaitForSingleObject(process, 5000);
                    break;
                }
            } else {
                strikes = 0
            }
        }
        let _ = CloseHandle(process);
        let _ = fs::remove_file(alive);
        if read::<Journal>(JOURNAL).is_some_and(|j| j.owner == pid) {
            mark_failure();
            recover()?;
        }
        Ok(())
    }
}
pub fn request_exit() -> Result<()> {
    unsafe {
        let h = primary();
        if !h.is_invalid() {
            PostMessageW(h, RESTORE, WPARAM(0), LPARAM(0))?;
            for _ in 0..160 {
                if !IsWindow(h).as_bool() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            if IsWindow(h).as_bool() {
                return Err(E_FAIL.into());
            }
        }
        recover()
    }
}
