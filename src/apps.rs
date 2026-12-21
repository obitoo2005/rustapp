use island::model::Profile;
use std::{collections::BTreeSet, os::windows::process::CommandExt, process::Command};
use windows::{
    Win32::{
        Foundation::*,
        System::Threading::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

pub const PACK: [&str; 48] = [
    "Windows",
    "Explorer",
    "Edge",
    "Chrome",
    "Firefox",
    "Brave",
    "Opera",
    "Store",
    "Outlook",
    "Teams",
    "Phone Link",
    "Calendar",
    "People",
    "To Do",
    "Notepad",
    "OneDrive",
    "Word",
    "Excel",
    "PowerPoint",
    "OneNote",
    "Designer",
    "Copilot",
    "Clipchamp",
    "Xbox",
    "Photos",
    "Camera",
    "Paint",
    "Snipping Tool",
    "Media Player",
    "Music",
    "Recorder",
    "Maps",
    "Settings",
    "Clock",
    "Calculator",
    "Weather",
    "Sticky Notes",
    "Terminal",
    "Security",
    "Task Manager",
    "This PC",
    "Network",
    "Documents",
    "Downloads",
    "Pictures",
    "Videos",
    "Control Panel",
    "Recycle Bin",
];
#[derive(Clone, Debug)]
pub struct App {
    pub name: String,
    pub target: String,
    pub icon: Option<usize>,
}
fn aliases(i: usize) -> &'static str {
    match i {
        0 => "start launcher",
        1 => "files file explorer",
        2 => "msedge microsoft edge",
        3 => "google chrome",
        5 => "brave browser",
        7 => "microsoft store",
        8 => "mail",
        9 => "msteams microsoft teams",
        10 => "your phone",
        13 => "microsoft to do",
        15 => "microsoft onedrive",
        28 => "windows media player",
        30 => "sound recorder voice recorder",
        34 => "calc",
        37 => "windows terminal powershell",
        38 => "windows security",
        39 => "taskmgr",
        40 => "computer",
        47 => "trash",
        _ => "",
    }
}
fn icon_for(name: &str) -> Option<usize> {
    let n = name.to_lowercase();
    PACK.iter().position(|a| a.to_lowercase() == n).or_else(|| {
        PACK.iter().enumerate().position(|(i, a)| {
            (!aliases(i).is_empty() && n.len() > 3 && aliases(i).contains(&n))
                || n == format!("microsoft {}", a.to_lowercase())
                || n.starts_with(&format!("{} (", a.to_lowercase()))
        })
    })
}
pub fn builtins() -> Vec<App> {
    [
        (0, "@apps"),
        (1, "explorer.exe"),
        (14, "notepad.exe"),
        (26, "mspaint.exe"),
        (27, "ms-screenclip:"),
        (32, "ms-settings:"),
        (34, "calc.exe"),
        (38, "windowsdefender:"),
        (39, "taskmgr.exe"),
        (40, "shell:MyComputerFolder"),
        (41, "shell:NetworkPlacesFolder"),
        (42, "shell:Personal"),
        (43, "shell:Downloads"),
        (44, "shell:My Pictures"),
        (45, "shell:My Video"),
        (46, "control.exe"),
        (47, "shell:RecycleBinFolder"),
    ]
    .into_iter()
    .map(|(i, s)| App {
        name: PACK[i].into(),
        target: s.into(),
        icon: Some(i),
    })
    .collect()
}
pub fn index() -> Vec<App> {
    let mut list = builtins();
    let mut ids = BTreeSet::new();
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    if let Ok(out)=Command::new(format!(r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoProfile","-NonInteractive","-Command",r#"[Console]::OutputEncoding=[Text.UTF8Encoding]::new(); Get-StartApps | ForEach-Object { [Console]::WriteLine($_.Name + "`t" + $_.AppID) }"#]).creation_flags(0x08000000).output(){
        for line in String::from_utf8_lossy(&out.stdout).lines(){
            let Some((name,id))=line.split_once('\t')else{continue};
            if id.is_empty()||!ids.insert(id.to_lowercase())||name.is_empty(){continue}
            let icon=icon_for(name);
            let label=icon.map(|i|PACK[i]).unwrap_or(name);
            if list.iter().any(|a|a.name.eq_ignore_ascii_case(label)){continue}
            list.push(App{name:label.to_owned(),target:format!(r"shell:AppsFolder\{id}"),icon});
        }
    }
    list.sort_by_key(|a| (a.icon.unwrap_or(100), a.name.to_lowercase()));
    list
}
pub fn search<'a>(all: &'a [App], q: &str, p: &Profile, folder: &str) -> Vec<&'a App> {
    let q = q.trim().to_lowercase();
    let mut a: Vec<_> = all
        .iter()
        .filter(|a| {
            if !folder.is_empty() && !p.folders.get(folder).is_some_and(|f| f.contains(&a.name)) {
                return false;
            }
            q.is_empty()
                || a.name.to_lowercase().contains(&q)
                || a.icon.is_some_and(|i| aliases(i).contains(&q))
        })
        .collect();
    if !q.is_empty() {
        a.sort_by_key(|a| {
            (
                !p.pins.contains(&a.name),
                !a.name.to_lowercase().starts_with(&q),
            )
        })
    }
    a
}
pub fn open(target: &str) -> bool {
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(target),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 > 32
    }
}
#[derive(Clone, Debug)]
pub struct Window {
    pub hwnd: HWND,
    pub title: String,
    pub exe: String,
}
impl Window {
    pub fn matches(&self, name: &str) -> bool {
        let n = name.to_lowercase();
        self.exe == n
            || self.title.to_lowercase().contains(&n)
            || icon_for(name).is_some_and(|i| {
                !self.exe.is_empty() && aliases(i).split_whitespace().any(|s| s == self.exe)
            })
    }
    pub fn switch(&self, was: HWND) {
        unsafe {
            if !IsWindow(self.hwnd).as_bool() {
                return;
            }
            if was == self.hwnd && !IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindowAsync(self.hwnd, SW_MINIMIZE);
            } else {
                if IsIconic(self.hwnd).as_bool() {
                    let _ = ShowWindowAsync(self.hwnd, SW_RESTORE);
                }
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
    }
}
pub fn windows() -> Vec<Window> {
    unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> BOOL {
        unsafe {
            let list = &mut *(data.0 as *mut Vec<Window>);
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid == std::process::id()
                || !IsWindowVisible(h).as_bool()
                || GetWindow(h, GW_OWNER).0 != 0
                || GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 as isize != 0
            {
                return TRUE;
            }
            let mut b = [0u16; 512];
            let len = GetWindowTextW(h, &mut b);
            if len == 0 {
                return TRUE;
            }
            let title = String::from_utf16_lossy(&b[..len as usize]);
            if title == "Program Manager" {
                return TRUE;
            }
            let mut exe = String::new();
            if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut size = b.len() as u32;
                if QueryFullProcessImageNameW(
                    process,
                    PROCESS_NAME_FORMAT(0),
                    PWSTR(b.as_mut_ptr()),
                    &mut size,
                )
                .is_ok()
                {
                    exe = String::from_utf16_lossy(&b[..size as usize])
                        .rsplit('\\')
                        .next()
                        .unwrap_or_default()
                        .to_lowercase()
                        .trim_end_matches(".exe")
                        .to_owned();
                }
                let _ = CloseHandle(process);
            }
            list.push(Window {
                hwnd: h,
                title,
                exe,
            });
            TRUE
        }
    }
    let mut list = Vec::new();
    unsafe {
        let _ = EnumWindows(
            Some(collect),
            LPARAM((&mut list as *mut Vec<Window>) as isize),
        );
    }
    list
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_pins_and_aliases() {
        let items = builtins();
        assert_eq!(
            search(&items, "trash", &Profile::default(), "")[0].name,
            "Recycle Bin"
        );
        assert_eq!(PACK.len(), 48);
    }
}

pub fn brightness(value: Option<u32>) -> Option<u32> {
    // The fixed script takes only an internally clamped integer. No profile text is interpreted.
    let root = std::env::var("SystemRoot").ok()?;
    let mut script = String::from(
        r"$ErrorActionPreference='Stop'; $device = Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness | Where-Object Active | Select-Object -First 1; if (!$device) { exit 1 }; ",
    );
    if let Some(v) = value {
        script.push_str(&format!("$methods=Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods | Where-Object InstanceName -eq $device.InstanceName; Invoke-CimMethod -InputObject $methods -MethodName WmiSetBrightness -Arguments @{{Timeout=[uint32]0;Brightness=[byte]{}}} | Out-Null; $device=Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness | Where-Object Active | Select-Object -First 1; ",v.min(100)));
    }
    script.push_str("[Console]::WriteLine($device.CurrentBrightness)");
    let out = Command::new(format!(
        r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"
    ))
    .args(["-NoProfile", "-NonInteractive", "-Command", &script])
    .creation_flags(0x08000000)
    .output()
    .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| *v <= 100)
}
