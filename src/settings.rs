mod style;
use island::{
    atomic, home,
    model::{Portable, Profile, valid_name},
    read, save,
};
use serde_json::Value;
use std::{fs, path::PathBuf};
pub(crate) use style::paint_message;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::Dialogs::*, Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    },
    core::*,
};
pub const CONFIG: PCWSTR = w!("Island.Preferences");
pub const COMMAND: u32 = WM_APP + 30;
pub fn alert(h: HWND, s: &str) {
    unsafe {
        MessageBoxW(
            h,
            &HSTRING::from(s),
            w!("Island Desktop"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
pub fn confirm(h: HWND, s: &str) -> bool {
    unsafe {
        MessageBoxW(
            h,
            &HSTRING::from(s),
            w!("Island Desktop"),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        ) == IDYES
    }
}
pub fn pick(h: HWND, image: bool) -> Option<PathBuf> {
    unsafe {
        let mut file = [0u16; 32768];
        let mut d = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: h,
            lpstrFilter: if image {
                w!("Pictures\0*.png;*.jpg;*.jpeg\0\0")
            } else {
                w!("Profiles\0*.json\0\0")
            },
            lpstrFile: PWSTR(file.as_mut_ptr()),
            nMaxFile: file.len() as u32,
            Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST,
            ..Default::default()
        };
        GetOpenFileNameW(&mut d).as_bool().then(|| {
            PathBuf::from(String::from_utf16_lossy(
                &file[..file.iter().position(|c| *c == 0).unwrap_or(0)],
            ))
        })
    }
}
pub fn load() -> (Profile, bool) {
    let broken = home().join("profile.json").exists();
    if let Some(p) = read::<Profile>("profile.json").filter(Profile::valid) {
        return (p, false);
    }
    (
        read::<Profile>("last-good.json")
            .filter(Profile::valid)
            .unwrap_or_default(),
        broken,
    )
}
pub fn persist(p: &Profile) -> bool {
    if !p.valid() {
        return false;
    }
    if let Some(last) = read::<Profile>("profile.json").filter(Profile::valid) {
        let _ = save("last-good.json", &last);
    }
    save("profile.json", p)
        .and_then(|_| save(&format!("profiles/{}.json", p.name), p))
        .is_ok()
}
fn text(h: HWND) -> String {
    unsafe {
        let mut b = vec![0u16; GetWindowTextLengthW(h).clamp(0, 65535) as usize + 1];
        let n = GetWindowTextW(h, &mut b);
        String::from_utf16_lossy(&b[..n as usize])
    }
}
fn set(h: HWND, s: &str) {
    unsafe {
        let _ = SetWindowTextW(h, &HSTRING::from(s));
    }
}
fn section(k: &str) -> &'static str {
    match k {
        "media" | "radios" | "audio" | "notifications" | "presentation" | "allow"
        | "quiet_start" | "quiet_end" => "Privacy",
        "hover" | "collapse" | "expand" | "fold" | "fps" | "reduced" | "magnify" => "Motion",
        "theme" | "name" | "monitor" | "scale" | "rtl" | "contrast" | "accent" | "transparency"
        | "reflections" => "Display",
        "pins" | "dock_size" | "auto_dock" | "indicators" | "fullscreen" | "hour24"
        | "hide_taskbar" => "Bars",
        "coast" | "wallpaper" | "widgets" | "widget_size" | "right_widgets" | "city"
        | "fahrenheit" | "widget_photo" | "files" => "Desktop",
        "icons" | "columns" | "folders" => "Apps",
        _ => "Island",
    }
}
fn friendly(k: &str) -> &'static str {
    match k {
        "accent" => "Accent color",
        "allow" => "Notification allowlist",
        "audio" => "Audio cues",
        "auto_dock" => "Auto-hide dock",
        "city" => "Weather city",
        "coast" => "Sunset coast preset",
        "collapse" => "Collapse delay (ms)",
        "columns" => "Apps grid columns",
        "contrast" => "High contrast",
        "dock_size" => "Dock icon size",
        "expand" => "Expand duration (ms)",
        "fahrenheit" => "Fahrenheit units",
        "files" => "Desktop files",
        "fold" => "Fold duration (ms)",
        "folders" => "App folders",
        "fps" => "Frame rate (FPS)",
        "fullscreen" => "Hide in fullscreen",
        "hidden" => "Hidden providers",
        "hide_taskbar" => "Hide Windows taskbar",
        "hour24" => "24-hour clock",
        "hover" => "Hover dwell (ms)",
        "icons" => "Custom app icons",
        "indicators" => "Running indicators",
        "initial" => "Default tab",
        "magnify" => "Dock magnification",
        "media" => "Media access",
        "monitor" => "Monitor index",
        "name" => "Profile name",
        "notifications" => "Notifications",
        "offset" => "Horizontal offset",
        "pins" => "Pinned dock apps",
        "presentation" => "Presentation mode",
        "quiet_end" => "Quiet hours end",
        "quiet_start" => "Quiet hours start",
        "radios" => "Wi-Fi & Bluetooth",
        "radius" => "Corner radius",
        "recovery_key" => "Recovery shortcut key",
        "reduced" => "Reduce motion",
        "reflections" => "Edge reflections",
        "right_widgets" => "Widgets on right",
        "rtl" => "Right-to-left layout",
        "scale" => "UI scale (%)",
        "theme" => "Theme",
        "transparency" => "Liquid Glass",
        "wallpaper" => "Show wallpaper",
        "widget_photo" => "Photo widget",
        "widget_size" => "Widget size (%)",
        "widgets" => "Desktop widgets",
        "width" => "Apps panel width",
        _ => "Setting",
    }
}
fn hint(k: &str) -> &'static str {
    match k {
        "hide_taskbar" => "Opt in to Windows taskbar auto-hide on next activation.",
        "city" => "City sent to Open-Meteo for weather. Leave blank to disconnect.",
        "recovery_key" => "Ctrl + Alt + Shift plus F1–F11 (112–122). Applied next activation.",
        "icons" => "Map app names to icon numbers 0–47. Right-click an app to choose.",
        "initial" => "Starting tab when opening the Island: Live, Controls or Apps.",
        "name" => "Enter a profile name, then click Apply to save a named copy.",
        "reflections" => "Follow the pointer with a subtle edge light. Off when motion is reduced.",
        "theme" => "Light, Dark or System. The compact Island stays pure black.",
        "monitor" => "Display index starting at 0. Change while in preview.",
        "media" => "Read Windows media titles, album artwork and playback controls.",
        "radios" => "Read Windows Wi-Fi and Bluetooth status.",
        "notifications" => "Requires packaged listener permission and an app allowlist.",
        "pins" | "allow" | "hidden" => "JSON list of names in double quotes.",
        "folders" => "JSON object mapping folder names to lists of app names.",
        "accent" => "Highlight color as an RGB integer (0–16777215; default 1416191).",
        _ => "Changes update the preview live. Reset section restores its defaults.",
    }
}
pub enum Event {
    Nothing,
    Apply(Box<Profile>),
    Restore,
    Picture(bool),
    ResetSafety,
}
#[test]
fn native_settings_themes() {
    use island::{model::Theme, paint::Paint};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    let out = std::path::Path::new("evidence");
    fs::create_dir_all(out).unwrap();
    unsafe {
        let class = WNDCLASSW {
            hInstance: HINSTANCE(GetModuleHandleW(None).unwrap().0),
            lpszClassName: CONFIG,
            lpfnWndProc: Some(crate::platform::settings_handler),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let mut settings = Settings::new(1.);
        let mut paint = Paint::new().unwrap();
        let mut r = RECT::default();
        GetClientRect(settings.h, &mut r).unwrap();
        for (mode, name) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
            let p = Profile {
                theme: mode,
                ..Default::default()
            };
            settings.theme(&p);
            settings.populate(&p);
            assert!(settings.selected().is_some());
            let mut frame = paint.begin(r.right, r.bottom, 1.).unwrap();
            paint.end(&frame).unwrap();
            frame.print_client(settings.h);
            frame
                .capture(&out.join(format!("Settings-{name}.png")))
                .unwrap();
        }
        set(settings.filter, "city");
        settings.populate(&Profile::default());
        assert_eq!(settings.selected(), Some("city"));
    }
}
pub struct Settings {
    pub h: HWND,
    fonts: [HFONT; 2],
    filter: HWND,
    list: HWND,
    edit: HWND,
    label: HWND,
    help: HWND,
    keys: Vec<String>,
    undo: Vec<Profile>,
}
impl Settings {
    pub fn new(scale: f32) -> Self {
        unsafe {
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let scale = scale.min(sw as f32 / 760.).min(sh as f32 / 580.);
            let px = |n: i32| (n as f32 * scale) as i32;
            let win_style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let mut wr = RECT {
                left: 0,
                top: 0,
                right: px(720),
                bottom: px(524),
            };
            let _ = AdjustWindowRectEx(&mut wr, win_style, false, WS_EX_CONTROLPARENT);
            let h = CreateWindowExW(
                WS_EX_CONTROLPARENT,
                CONFIG,
                w!("Island Desktop • Settings"),
                win_style,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                wr.right - wr.left,
                wr.bottom - wr.top,
                None,
                None,
                None,
                None,
            );
            let fonts = [
                (13, 400, w!("Segoe UI Variable Text")),
                (21, 600, w!("Segoe UI Variable Display")),
            ]
            .map(|(size, weight, family)| {
                CreateFontW(
                    -px(size),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    CLEARTYPE_QUALITY.0 as u32,
                    0,
                    family,
                )
            });
            style::init(h, scale);
            let child = |class: PCWSTR,
                         s: &str,
                         id: isize,
                         [x, y, w, hgt]: [i32; 4],
                         style: WINDOW_STYLE| {
                let c = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class,
                    &HSTRING::from(s),
                    WS_CHILD
                        | WS_VISIBLE
                        | style
                        | if id >= 10 {
                            WINDOW_STYLE(BS_OWNERDRAW as u32)
                        } else {
                            WINDOW_STYLE(0)
                        },
                    px(x),
                    px(y),
                    px(w),
                    px(hgt),
                    h,
                    HMENU(id),
                    None,
                    None,
                );
                SendMessageW(
                    c,
                    WM_SETFONT,
                    WPARAM(fonts[usize::from(id == 4)].0 as usize),
                    LPARAM(1),
                );
                c
            };
            let label = |s: &str, b| child(w!("STATIC"), s, 0, b, WINDOW_STYLE(0));
            child(
                w!("STATIC"),
                "&Settings",
                4,
                [20, 14, 240, 34],
                WINDOW_STYLE(0),
            );
            label("Search", [304, 22, 64, 22]);
            let filter = child(
                w!("EDIT"),
                "",
                1,
                [390, 24, 298, 18],
                WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            );
            let list = child(
                w!("LISTBOX"),
                "",
                2,
                [24, 68, 254, 368],
                WS_TABSTOP
                    | WS_VSCROLL
                    | WINDOW_STYLE(
                        (LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS)
                            as u32,
                    ),
            );
            SendMessageW(list, LB_SETITEMHEIGHT, WPARAM(0), LPARAM(px(40) as isize));
            let name = label("Value", [304, 64, 396, 22]);
            let edit = child(
                w!("EDIT"),
                "",
                3,
                [316, 100, 372, 18],
                WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            );
            let help = label("", [304, 136, 396, 54]);
            for (i, s) in [
                "Apply",
                "Toggle",
                "Undo",
                "Reset section",
                "Factory reset",
                "Load profile",
                "Export JSON",
                "Import JSON",
                "Open folder",
                "Wallpaper",
                "Widget photo",
                "Safe reset",
            ]
            .iter()
            .enumerate()
            {
                child(
                    w!("BUTTON"),
                    s,
                    i as isize + 10,
                    [
                        304 + (i % 3) as i32 * 135,
                        204 + (i / 3) as i32 * 44,
                        126,
                        34,
                    ],
                    WS_TABSTOP,
                );
            }
            label(
                "Profile changes save automatically. For Load profile, type its name in Value.",
                [18, 452, 684, 20],
            );
            child(
                w!("BUTTON"),
                "Restore Windows",
                22,
                [18, 478, 148, 32],
                WS_TABSTOP,
            );
            child(
                w!("BUTTON"),
                "Close settings",
                23,
                [568, 478, 132, 32],
                WS_TABSTOP,
            );
            Self {
                h,
                fonts,
                filter,
                list,
                edit,
                label: name,
                help,
                keys: Vec::new(),
                undo: vec![],
            }
        }
    }
    pub fn choose_city(&mut self, p: &Profile) {
        set(self.filter, "city");
        self.show(p);
        unsafe {
            SetFocus(self.edit);
            SendMessageW(self.edit, 0x00b1, WPARAM(0), LPARAM(-1));
        }
    }
    pub fn show(&mut self, p: &Profile) {
        unsafe {
            self.theme(p);
            self.populate(p);
            let _ = ShowWindow(self.h, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(self.h);
            SetFocus(self.filter);
        }
    }
    pub fn theme(&self, p: &Profile) {
        style::theme(
            self.h,
            self.list,
            p.theme.dark(crate::platform::windows_dark()),
            p.contrast || crate::platform::high_contrast(),
        );
    }
    fn selected(&self) -> Option<&str> {
        let i = unsafe { SendMessageW(self.list, LB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
        self.keys.get(i as usize).map(String::as_str)
    }
    fn populate(&mut self, p: &Profile) {
        unsafe {
            let selected = self.selected().map(str::to_owned);
            let q = text(self.filter).to_lowercase();
            SendMessageW(self.list, LB_RESETCONTENT, WPARAM(0), LPARAM(0));
            self.keys.clear();
            let v = serde_json::to_value(p).unwrap();
            for k in v
                .as_object()
                .unwrap()
                .keys()
                .filter(|k| k.as_str() != "version")
            {
                let s = format!("{}  /  {}", section(k), friendly(k));
                if !s.to_lowercase().contains(&q) && !k.to_lowercase().contains(&q) {
                    continue;
                }
                self.keys.push(k.clone());
                let name = HSTRING::from(s);
                SendMessageW(
                    self.list,
                    LB_ADDSTRING,
                    WPARAM(0),
                    LPARAM(name.as_ptr() as isize),
                );
            }
            let i = self
                .keys
                .iter()
                .position(|x| Some(x) == selected.as_ref())
                .unwrap_or(0);
            SendMessageW(self.list, LB_SETCURSEL, WPARAM(i), LPARAM(0));
            self.describe(p);
        }
    }
    fn describe(&self, p: &Profile) {
        let Some(k) = self.selected() else {
            set(self.label, "No matches");
            set(self.edit, "");
            set(self.help, "");
            return;
        };
        let v = serde_json::to_value(p).unwrap();
        let default = serde_json::to_value(Profile::default()).unwrap();
        let source = if v[k] == default[k] {
            "Default"
        } else {
            p.name.as_str()
        };
        set(self.label, &format!("&Value • {source}"));
        set(
            self.edit,
            &v[k]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| v[k].to_string()),
        );
        set(self.help, hint(k));
    }
    pub fn command(&mut self, w: usize, p: &Profile) -> Event {
        let id = w & 65535;
        let event = w >> 16;
        let input = text(self.edit);
        let mut value = serde_json::to_value(p).unwrap();
        let default = serde_json::to_value(Profile::default()).unwrap();
        let k = self.selected().unwrap_or("");
        match id {
            1 if event == EN_CHANGE as usize => self.populate(p),
            2 if event == LBN_SELCHANGE as usize => self.describe(p),
            10 | 11 if !k.is_empty() => {
                if id == 11 && value[k].is_boolean() {
                    value[k] = Value::Bool(!value[k].as_bool().unwrap())
                } else if value[k].is_string() {
                    value[k] = Value::String(input)
                } else if let Ok(v) = serde_json::from_str::<Value>(&input) {
                    value[k] = v
                } else {
                    alert(self.h, "Enter a valid number, boolean or JSON value.");
                    return Event::Nothing;
                }
            }
            12 => {
                if let Some(old) = self.undo.pop() {
                    self.populate(&old);
                    return Event::Apply(Box::new(old));
                }
            }
            13 => {
                for (key, v) in value.as_object_mut().unwrap() {
                    if section(key) == section(k) {
                        *v = default[key].clone()
                    }
                }
            }
            14 if confirm(self.h, "Reset this theme to factory defaults?") => value = default,
            15 if valid_name(&input) => {
                if let Some(profile) = read::<Profile>(&format!("profiles/{input}.json")) {
                    value = serde_json::to_value(profile).unwrap()
                } else {
                    alert(self.h, "No saved profile with that name.")
                }
            }
            16 => {
                let path = home().join(format!("{}-portable.json", p.name));
                let data = Portable {
                    format: 1,
                    profile: p.portable(),
                    assets: vec![],
                };
                if atomic(&path, &serde_json::to_vec_pretty(&data).unwrap()).is_ok() {
                    alert(self.h, &format!("Saved {}", path.display()))
                } else {
                    alert(self.h, "Unable to export profile.")
                }
            }
            17 => {
                if let Some(path) = pick(self.h, false) {
                    let result = path
                        .metadata()
                        .ok()
                        .filter(|m| m.len() <= 131072)
                        .and_then(|_| fs::read(&path).ok())
                        .and_then(|b| Portable::parse(&b));
                    if let Some(new) = result {
                        let msg = format!(
                            "{} • {} pinned apps • {}% scale\nYes replaces the theme. No merges non-default values. Cancel keeps this theme.",
                            new.name,
                            new.pins.len(),
                            new.scale
                        );
                        let choice = unsafe {
                            MessageBoxW(
                                self.h,
                                &HSTRING::from(msg),
                                w!("Import preview"),
                                MB_YESNOCANCEL | MB_DEFBUTTON3,
                            )
                        };
                        let other = serde_json::to_value(new).unwrap();
                        if choice == IDYES {
                            value = other
                        } else if choice == IDNO {
                            for (key, v) in value.as_object_mut().unwrap() {
                                if other[key] != default[key] {
                                    *v = other[key].clone()
                                }
                            }
                        }
                    } else {
                        alert(self.h, "Invalid or unsafe profile. Nothing was changed.")
                    }
                }
            }
            18 => {
                crate::apps::open(&home().to_string_lossy());
            }
            19 | 20 => return Event::Picture(id == 20),
            21 if confirm(
                self.h,
                "After resolving the startup problem, re-enable activation?",
            ) =>
            {
                return Event::ResetSafety;
            }
            22 => return Event::Restore,
            23 => unsafe {
                let _ = ShowWindow(self.h, SW_HIDE);
            },
            _ => {}
        }
        if value == serde_json::to_value(p).unwrap() {
            return Event::Nothing;
        }
        if let Ok(new) = serde_json::from_value::<Profile>(value)
            && new.valid()
        {
            if self.undo.len() >= 20 {
                self.undo.remove(0);
            }
            self.undo.push(p.clone());
            self.populate(&new);
            Event::Apply(Box::new(new))
        } else {
            alert(
                self.h,
                "Invalid value or outside the supported range. The previous theme is unchanged.",
            );
            Event::Nothing
        }
    }
}
