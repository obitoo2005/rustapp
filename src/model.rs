use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tab {
    #[default]
    Live,
    Controls,
    Apps,
}
#[derive(Default, Debug)]
pub struct Motion {
    pub tab: Tab,
    pub expanded: bool,
    pub held: bool,
    pub over: bool,
    pub dwell: Option<u64>,
    pub value: f32,
    velocity: f32,
    origin: f32,
    start_speed: f32,
    when: u64,
    pub changed: u64,
}
impl Motion {
    pub fn pointer(&mut self, inside: bool, ms: u64, p: &Profile) {
        if self.over != inside {
            self.over = inside;
            self.dwell = Some(ms + if inside { p.hover } else { p.collapse });
        }
    }
    pub fn show(&mut self, open: bool, ms: u64) {
        self.dwell = None;
        if open != self.expanded {
            self.origin = self.value;
            self.start_speed = self.velocity;
            self.when = ms;
            self.expanded = open;
        }
    }
    pub fn select(&mut self, tab: Tab, ms: u64) {
        self.show(true, ms);
        if self.tab != tab {
            self.tab = tab;
            self.changed = ms
        }
    }
    pub fn tick(&mut self, ms: u64, p: &Profile) -> bool {
        if !self.held && self.dwell.is_some_and(|v| ms >= v) {
            self.show(self.over, ms)
        }
        let goal = if self.expanded { 1. } else { 0. };
        let duration = if self.expanded { p.expand } else { p.fold } as f32;
        let u = if p.reduced {
            1.
        } else {
            (ms.saturating_sub(self.when) as f32 / duration).min(1.)
        };
        let frame = crate::design::Spring::transition(
            self.origin,
            self.start_speed,
            goal,
            duration,
            u * duration,
        );
        self.value = frame.value;
        self.velocity = frame.velocity;
        u < 1. && self.origin != goal
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    pub theme: Theme,
    pub version: u8,
    pub name: String,
    pub coast: bool,
    pub widgets: bool,
    pub hide_taskbar: bool,
    pub wallpaper: bool,
    pub reduced: bool,
    pub contrast: bool,
    pub presentation: bool,
    pub auto_dock: bool,
    pub magnify: bool,
    pub fullscreen: bool,
    pub hover: u64,
    pub collapse: u64,
    pub expand: u64,
    pub fold: u64,
    pub fps: u32,
    pub radius: u32,
    pub width: u32,
    pub scale: u32,
    pub dock_size: u32,
    pub hour24: bool,
    pub recovery_key: u32,
    pub monitor: u32,
    pub offset: i32,
    pub initial: Tab,
    pub pins: Vec<String>,
    pub hidden: Vec<String>,
    pub folders: BTreeMap<String, Vec<String>>,
    pub icons: BTreeMap<String, u8>,
    pub city: String,
    pub fahrenheit: bool,
    pub media: bool,
    pub radios: bool,
    pub notifications: bool,
    pub allow: Vec<String>,
    pub quiet_start: u32,
    pub quiet_end: u32,
    pub files: bool,
    pub widget_size: u32,
    pub right_widgets: bool,
    pub rtl: bool,
    pub indicators: bool,
    pub columns: usize,
    pub accent: u32,
    pub widget_photo: bool,
    pub transparency: bool,
    pub reflections: bool,
    pub audio: bool,
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}
impl Theme {
    pub fn dark(self, windows_dark: bool) -> bool {
        match self {
            Self::System => windows_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            version: 1,
            name: "Personal".into(),
            coast: false,
            widgets: false,
            hide_taskbar: false,
            wallpaper: true,
            reduced: false,
            contrast: false,
            presentation: false,
            auto_dock: false,
            magnify: true,
            fullscreen: true,
            hover: 140,
            collapse: 300,
            expand: 220,
            fold: 170,
            fps: 60,
            radius: 56,
            width: 912,
            scale: 100,
            dock_size: 44,
            hour24: false,
            recovery_key: 0x7a,
            monitor: 0,
            offset: 0,
            initial: Tab::Live,
            pins: [
                "Windows",
                "Explorer",
                "Edge",
                "Phone Link",
                "Outlook",
                "Maps",
                "Photos",
                "Teams",
                "Calendar",
                "People",
                "To Do",
                "Notepad",
                "Media Player",
                "Music",
                "Word",
                "Excel",
                "PowerPoint",
                "Store",
                "Settings",
            ]
            .map(String::from)
            .to_vec(),
            hidden: vec![],
            folders: BTreeMap::new(),
            icons: BTreeMap::new(),
            city: String::new(),
            fahrenheit: false,
            media: false,
            radios: false,
            notifications: false,
            allow: vec![],
            quiet_start: 22,
            quiet_end: 7,
            files: false,
            widget_size: 100,
            right_widgets: false,
            rtl: false,
            indicators: true,
            columns: 8,
            accent: 0x159bff,
            widget_photo: false,
            transparency: true,
            reflections: false,
            audio: true,
        }
    }
}
pub fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 48 && s.chars().all(|c| c.is_alphanumeric() || " _-".contains(c))
}
impl Profile {
    pub fn preferences(&self) -> [bool; 4] {
        [self.transparency, self.magnify, self.widgets, self.reduced]
    }
    pub fn valid(&self) -> bool {
        self.version == 1
            && valid_name(&self.name)
            && self.city.len() <= 128
            && self.monitor < 32
            && (50..=2000).contains(&self.hover)
            && (100..=5000).contains(&self.collapse)
            && (50..=1200).contains(&self.expand)
            && (50..=1200).contains(&self.fold)
            && (24..=144).contains(&self.fps)
            && (12..=96).contains(&self.radius)
            && (400..=1400).contains(&self.width)
            && (80..=200).contains(&self.scale)
            && (28..=80).contains(&self.dock_size)
            && (0x70..=0x7a).contains(&self.recovery_key)
            && (-800..=800).contains(&self.offset)
            && self.pins.len() <= 64
            && self.icons.values().all(|i| *i < 48)
            && self.folders.len() <= 48
            && self.quiet_start < 24
            && self.quiet_end < 24
            && (70..=160).contains(&self.widget_size)
            && (3..=10).contains(&self.columns)
            && self.accent <= 0xffffff
            && self
                .pins
                .iter()
                .chain(&self.hidden)
                .chain(&self.allow)
                .chain(self.folders.values().flatten())
                .all(|s| s.len() <= 256 && !s.chars().any(char::is_control))
    }
    pub fn quiet(&self, h: u32) -> bool {
        if self.quiet_start > self.quiet_end {
            h >= self.quiet_start || h < self.quiet_end
        } else {
            (self.quiet_start..self.quiet_end).contains(&h)
        }
    }
    pub fn portable(&self) -> Self {
        Self {
            hide_taskbar: false,
            monitor: 0,
            city: String::new(),
            media: false,
            radios: false,
            notifications: false,
            allow: vec![],
            files: false,
            widget_photo: false,
            ..self.clone()
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Portable {
    pub format: u32,
    pub profile: Profile,
    pub assets: Vec<String>,
}
impl Portable {
    pub fn parse(b: &[u8]) -> Option<Profile> {
        if b.len() > 131072 {
            return None;
        }
        let p: Self = serde_json::from_slice(b).ok()?;
        (p.format == 1 && p.profile.valid() && p.assets.is_empty()).then(|| p.profile.portable())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Timer {
    pub id: u64,
    pub title: String,
    pub deadline: u64,
    #[serde(default)]
    pub duration: u64,
    pub paused: Option<u64>,
    pub alerted: bool,
}
impl Timer {
    pub fn remaining(&self, now: u64) -> u64 {
        self.paused
            .unwrap_or_else(|| self.deadline.saturating_sub(now))
    }
    pub fn toggle(&mut self, now: u64) {
        if let Some(left) = self.paused.take() {
            self.deadline = now.saturating_add(left)
        } else {
            self.paused = Some(self.remaining(now))
        }
    }
}
pub fn elapsed(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Open(String),
    Toggle(u64),
    Cancel(u64),
    Media,
    Stop,
    Pause,
    Resume,
}
#[derive(Clone, Debug)]
pub struct Activity {
    pub id: String,
    pub provider: String,
    pub timestamp: u64,
    pub priority: u8,
    pub private: bool,
    pub label: String,
    pub detail: String,
    pub actions: Vec<Action>,
}
pub fn rank(items: &mut [Activity], pins: &[String]) {
    items.sort_by_key(|a| {
        (
            std::cmp::Reverse(a.priority),
            pins.iter().position(|id| id == &a.id).unwrap_or(usize::MAX),
            std::cmp::Reverse(a.timestamp),
        )
    });
}
#[derive(Debug, PartialEq)]
pub struct CalendarMonth {
    pub year: i32,
    pub number: usize,
    pub days: u16,
    pub first: u16,
}
impl CalendarMonth {
    pub fn at(year: u16, number: u16, offset: i32) -> Self {
        let index = (year as i32 * 12 + number as i32 - 1 + offset.clamp(-1200, 1200)).max(12);
        let year = index / 12;
        let number = (index % 12 + 1) as usize;
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][number - 1];
        let y = year - i32::from(number < 3);
        let first =
            ((y + y / 4 - y / 100 + y / 400 + [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][number - 1] + 1)
                % 7) as u16;
        Self {
            year,
            number,
            days,
            first,
        }
    }
}
#[test]
fn calendar_handles_new_year_and_leap_centuries() {
    assert_eq!(
        CalendarMonth::at(2024, 1, -1),
        CalendarMonth {
            year: 2023,
            number: 12,
            days: 31,
            first: 5
        }
    );
    assert_eq!(CalendarMonth::at(2000, 2, 0).days, 29);
    assert_eq!(CalendarMonth::at(2100, 2, 0).days, 28);
    assert_eq!(CalendarMonth::at(2026, 12, 1).first, 5);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_overrides_system() {
        assert!(Theme::System.dark(true));
        assert!(!Theme::System.dark(false));
        assert!(Theme::Dark.dark(false));
        assert!(!Theme::Light.dark(true));
    }
    #[test]
    fn dwell_and_retarget() {
        let mut m = Motion::default();
        let p = Profile::default();
        m.pointer(true, 0, &p);
        m.tick(139, &p);
        assert!(!m.expanded);
        m.tick(140, &p);
        m.tick(250, &p);
        assert_eq!(m.value, 0.5);
        m.show(false, 250);
        m.tick(250, &p);
        assert_eq!(m.value, 0.5);
        m.tick(420, &p);
        assert_eq!(m.value, 0.);
        m.show(true, 500);
        m.pointer(false, 501, &p);
        m.held = true;
        m.tick(802, &p);
        assert!(m.expanded);
        m.held = false;
        m.tick(803, &p);
        assert!(!m.expanded);
    }
    #[test]
    fn profile_round_trip() {
        let p = Profile::default();
        let mut data = Portable {
            format: 1,
            profile: p.clone(),
            assets: vec![],
        };
        assert_eq!(
            Portable::parse(&serde_json::to_vec(&data).unwrap()),
            Some(p)
        );
        data.assets.push("../app.exe".into());
        assert!(Portable::parse(&serde_json::to_vec(&data).unwrap()).is_none());
        assert!(Portable::parse(b"{}").is_none());
        assert!(Portable::parse(&vec![0; 131073]).is_none());
    }
    #[test]
    fn sleep_and_pause() {
        let mut t = Timer {
            id: 1,
            title: "Test".into(),
            deadline: 100,
            duration: 100,
            paused: None,
            alerted: false,
        };
        t.toggle(10);
        assert_eq!(t.remaining(500), 90);
        t.toggle(500);
        assert_eq!(t.remaining(580), 10);
        assert_eq!(t.remaining(999), 0);
    }
}
