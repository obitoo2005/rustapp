use crate::apps::{self, App, PACK, Window};
use island::{
    model::*,
    now,
    paint::*,
    providers::{self, Request, Snapshot},
    transfer::Download,
};
use windows::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};
pub const TOP: usize = 0;
pub const DOCK: usize = 1;
pub const PILL: usize = 2;
pub const BACK: usize = 3;
pub const WIDGET: usize = 4;
pub const WING: usize = 5;
pub const PANEL_W: f32 = 470.;
pub const PANEL_H: f32 = 608.;
const WIDE_INSET: f32 = 187.5;
pub fn controls_inset(w: f32) -> f32 {
    if w > 780. { WIDE_INSET } else { 99.5 }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Appearance,
    Mode(Theme),
    Preference(usize),
    Month(i32),
    City,
    Detached,
    Photo,
    Brightness,
    Menu,
    Settings,
    Activate,
    Confirm,
    Restore,
    Exit,
    Tab(Tab),
    Preset,
    Open(String),
    App(String),

    Volume,
    Mute,
    Seek,
    Media(u8),
    Timer,
    Focus,
    Toggle(u64),
    Cancel(u64),
    Record,
    Download,
    Transfer(bool),
    Page(i32),
    Search,
    Input,
    Submit,
    Folders,
    Activity(String),
    Pack(usize),
    Switch,
    File(String),
    Clock,
}
#[derive(Clone, Debug)]
pub struct Hit {
    pub b: Box4,
    pub action: Cmd,
    pub name: String,
}
impl Hit {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let [l, t, w, h] = self.b;
        x >= l && x < l + w && y >= t && y < t + h
    }
}
#[derive(Default, PartialEq, Clone, Copy)]
pub enum Input {
    #[default]
    None,
    Search,
    Timer,
    Download,
    Folder,
}
pub struct Ui {
    pub customize: bool,
    pub fx: crate::motion::Effects,
    pub windows_dark: bool,
    pub tip: f32,
    pub drag: Option<(Cmd, f32)>,
    pub profile: Profile,
    pub motion: Motion,
    pub snap: Snapshot,
    pub apps: Vec<App>,
    pub windows: Vec<Window>,
    pub timers: Vec<Timer>,
    pub download: Option<Download>,
    pub hits: [Vec<Hit>; 6],
    pub hover: Option<(usize, usize)>,
    pub focus: Option<usize>,
    pub active: bool,
    pub safe: bool,
    pub countdown: Option<u64>,
    pub query: String,
    pub input: Input,
    pub entry: String,
    pub folder: String,
    pub page: usize,
    pub pages: usize,
    pub live_page: usize,
    pub pack: Option<String>,
    pub month: i32,
    pub weather: Option<island::transfer::Forecast>,
    pub detached: bool,
    pub brightness: Option<u32>,
    pub files: Vec<(String, String)>,
    pub status: String,
    pub foreground: String,

    pub locked: bool,
    pub custom: bool,
    pub pins: Vec<String>,
    pub dismissed: Vec<String>,

    pub ms: u64,
    pub quiet: bool,
}
impl Ui {
    pub fn new(profile: Profile) -> Self {
        let mut motion = Motion::default();
        motion.select(profile.initial, 0);
        motion.show(false, 0);
        Self {
            fx: Default::default(),
            customize: false,
            windows_dark: false,
            tip: PANEL_W + 8. - WIDE_INSET,
            drag: None,
            profile,
            motion,
            snap: Snapshot::default(),
            apps: apps::builtins(),
            windows: vec![],
            timers: vec![],
            download: None,
            hits: Default::default(),
            hover: None,
            focus: None,
            active: false,
            safe: false,
            countdown: None,
            query: String::new(),
            input: Input::None,
            entry: String::new(),
            folder: String::new(),
            page: 0,
            pages: 1,
            live_page: 0,
            pack: None,
            month: 0,
            weather: None,
            detached: false,
            brightness: None,
            files: vec![],
            status: String::new(),
            foreground: String::new(),

            locked: false,
            custom: false,
            pins: vec![],
            dismissed: vec![],

            ms: 0,
            quiet: false,
        }
    }
    pub fn private(&self) -> bool {
        self.locked || self.profile.presentation
    }
    pub fn items(&self) -> Vec<Activity> {
        let mut a = providers::activities(&self.snap, &self.timers, now());
        if let Some(d) = &self.download {
            a.push(Activity {
                id: "transfer".into(),
                provider: "Transfer".into(),
                timestamp: 0,
                priority: 40,
                private: false,
                label: if d.state() == 1 { "Paused" } else { "Download" }.into(),
                detail: d.progress.lock().unwrap().clone(),
                actions: vec![Action::Pause, Action::Stop],
            })
        }
        if self.private() || self.quiet {
            a.retain(|a| !a.private || a.id == "media")
        }
        if self.private() {
            for i in &mut a {
                if i.private {
                    i.label = i.provider.clone();
                    i.detail.clear()
                }
            }
        }
        rank(&mut a, &self.pins);
        a
    }
    pub fn compact(&self) -> Vec<Activity> {
        let mut v = self.items();
        v.retain(|i| {
            i.id == "record"
                || (!self.dismissed.contains(&i.id) && !self.profile.hidden.contains(&i.provider))
        });
        v.truncate(2);
        v
    }
    pub fn size(&self, maxw: f32, maxh: f32) -> (f32, f32) {
        let empty = self.compact().is_empty();
        let compact = if empty { 94. } else { 304. };
        let (w, h) = if self.fx.width.value > 0. && self.countdown.is_none() {
            (self.fx.width.value, self.fx.height.value)
        } else {
            self.target_size()
        };
        let u = self.motion.value;
        (
            (compact + (w - compact) * u).min(maxw - 12.),
            (if empty {
                19. + (h - 19.) * u
            } else {
                38. + (h - 38.) * u
            })
            .min(maxh - 8.),
        )
    }
    pub fn dock_apps(&self) -> Vec<App> {
        let mut v = Vec::new();
        for n in &self.profile.pins {
            if let Some(a) = self.apps.iter().find(|a| a.name == *n)
                && !matches!(a.icon, Some(43 | 47))
            {
                v.push(a.clone())
            }
        }
        for win in &self.windows {
            if !win.exe.is_empty() && !v.iter().any(|a| win.matches(&a.name)) {
                v.push(
                    self.apps
                        .iter()
                        .find(|a| win.matches(&a.name))
                        .cloned()
                        .unwrap_or(App {
                            name: win.exe.clone(),
                            target: String::new(),
                            icon: None,
                        }),
                );
            }
        }
        for id in [43, 47] {
            if let Some(a) = self.apps.iter().find(|a| a.icon == Some(id)) {
                v.push(a.clone())
            }
        }
        v
    }
    pub fn picture(&self) -> &'static str {
        if self.custom {
            "custom"
        } else if self.profile.coast {
            "coast"
        } else {
            "wave"
        }
    }
    pub fn draw(&mut self, p: &mut Paint, surface: usize, w: f32, h: f32) {
        self.hits[surface].clear();
        p.dark = self.profile.theme.dark(self.windows_dark) || self.profile.contrast;
        p.rtl = self.profile.rtl;
        p.contrast = self.profile.contrast;
        let mut c = Scene {
            p,
            ui: self,
            layer: surface,
            w,
            h,
        };
        match surface {
            TOP => c.top(),
            DOCK => c.dock(),
            PILL => c.island(),
            BACK => c.preview(),
            WING => c.detached(),
            _ => c.widgets(),
        }
        if c.ui.profile.transparency
            && !c.ui.fx.instant
            && (surface != WING || c.ui.fx.panel.value > 0.98)
            && (surface != PILL || c.ui.motion.value > 0.98)
        {
            c.ui.fx.hover[surface].draw(c.p, surface);
        }
    }
}
struct Scene<'a> {
    p: &'a mut Paint,
    ui: &'a mut Ui,
    layer: usize,
    w: f32,
    h: f32,
}
fn open(s: &str) -> Cmd {
    Cmd::Open(s.into())
}
fn clock(t: SYSTEMTIME, h24: bool) -> String {
    let h = t.wHour;
    let m = t.wMinute;
    if h24 {
        format!("{h:02}:{m:02}")
    } else {
        format!(
            "{}:{m:02} {}",
            (h + 11) % 12 + 1,
            if h < 12 { "AM" } else { "PM" }
        )
    }
}
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
impl Scene<'_> {
    fn hit(&mut self, b: Box4, action: Cmd, name: &str) -> bool {
        let i = self.ui.hits[self.layer].len();
        let hot = self.ui.hover == Some((self.layer, i));
        let focus = self.layer == PILL && self.ui.focus == Some(i);
        if focus {
            self.p.fill(b, 10., self.ui.profile.accent, 0.65)
        } else if hot
            && (!self.ui.profile.transparency
                || self.ui.fx.instant
                || self.layer == BACK
                || self.p.contrast)
            && self.layer != DOCK
            && !matches!(
                action,
                Cmd::Tab(_) | Cmd::Volume | Cmd::Brightness | Cmd::Seek
            )
        {
            self.p.fill(b, 10., WHITE, 0.14)
        }
        self.ui.hits[self.layer].push(Hit {
            b,
            action,
            name: name.into(),
        });
        hot
    }
    fn button(&mut self, b: Box4, cmd: Cmd, name: &str, on: bool) {
        let light = !on && !self.p.dark && matches!(self.layer, BACK | WING);
        self.p.component(
            b,
            if on {
                Component::Primary
            } else {
                Component::Neutral
            },
            !light,
        );
        self.hit(b, cmd, name);
        self.p
            .text(b, name, 14., if light { 0x161922 } else { WHITE }, true)
    }
    fn glyph(&mut self, b: Box4, cmd: Cmd, g: &str, title: &str) {
        self.hit(b, cmd, title);
        let glass = self.layer == WING;
        let ink = if glass && !self.p.dark {
            0x0b0b0d
        } else {
            WHITE
        };
        let symbol = match g {
            "\u{e892}" => Some(10),
            "\u{e769}" => Some(11),
            "\u{e893}" => Some(12),
            "\u{e768}" => Some(13),
            "\u{e706}" => Some(6),
            "\u{e765}" => Some(4),
            "\u{e7f4}" => Some(5),
            _ => None,
        };
        if let Some(symbol) = symbol {
            self.p.symbol(b, symbol, ink);
            return;
        }

        self.p.text(
            b,
            g,
            if glass && b[2] > 80. {
                32.
            } else if glass && b[3] <= 40. {
                25.
            } else if glass {
                22.
            } else {
                19.
            },
            if glass && !self.p.dark {
                0x0b0b0d
            } else {
                WHITE
            },
            true,
        )
    }
    fn icon(&mut self, a: &App, x: f32, y: f32, n: f32) {
        let key = self
            .ui
            .profile
            .icons
            .get(&a.name)
            .map(|id| *id as usize)
            .or(a.icon);
        if key == Some(11) && self.p.image("calendar-face", [x, y, n, n]) {
            let date = unsafe { GetLocalTime() };
            self.p.typeface(
                [x, y + n * 0.02, n, n * 0.26],
                DAYS[date.wDayOfWeek as usize],
                n * 0.17,
                WHITE,
                true,
                600,
            );
            self.p.typeface(
                [x, y + n * 0.245, n, n * 0.69],
                &date.wDay.to_string(),
                n * 0.51,
                0x19191c,
                true,
                400,
            );
            return;
        }
        if key.is_none_or(|id| !self.p.image(&format!("{id:02}"), [x, y, n, n]))
            && !self.p.image(&a.target, [x, y, n, n])
        {
            self.p.fill([x, y, n, n], n * 0.23, 0x344e81, 1.);
            self.p.text(
                [x, y, n, n],
                &a.name.chars().take(1).collect::<String>(),
                n * 0.52,
                WHITE,
                true,
            );
        }
    }
    fn preview(&mut self) {
        let (w, h) = (self.w, self.h);
        self.p.fill([0., 0., w, h], 0., 0x62677d, 1.);
        self.p.image(self.ui.picture(), [0., 0., w, h]);
        let bw = 550f32.min(w - 24.);
        let x = (w - bw) / 2.;
        let y = h - 254.;
        let dark = self.p.dark;
        let ink = if dark { WHITE } else { 0x111217 };
        let muted = if dark { 0xd4d5df } else { 0x32343d };
        let card = [x, y, bw, 152.];
        let glass = self.ui.profile.transparency && !self.p.contrast;
        if glass {
            self.p.component(card, Component::Preview, dark);
            self.p.lens(card, 0.65, 0., 30.);
        } else {
            self.p
                .fill(card, 30., if dark { 0x15151b } else { WHITE }, 1.);
        }
        self.p.text(
            [x + 20., y + 8., bw - 40., 30.],
            if self.ui.safe {
                "Safe preview • activation paused"
            } else {
                "Island Desktop"
            },
            18.,
            ink,
            true,
        );
        self.p.text(
            [x + 14., y + 36., bw - 28., 23.],
            "Explorer, Start and Windows menus stay available.",
            14.,
            muted,
            true,
        );
        self.p.text(
            [x + 10., y + 58., bw - 20., 21.],
            if self.ui.profile.hide_taskbar {
                "Top bar + dock • Taskbar auto-hide requested • 20 s to confirm"
            } else {
                "Top bar + dock above the taskbar • 20 seconds to confirm"
            },
            13.,
            muted,
            true,
        );
        let n = (bw - 52.) / 3.;
        for (i, (cmd, name)) in [
            (
                Cmd::Preset,
                if self.ui.profile.coast {
                    "Clean wave"
                } else {
                    "Sunset coast"
                },
            ),
            (Cmd::Appearance, "Customize"),
            (
                if self.ui.safe {
                    Cmd::Exit
                } else {
                    Cmd::Activate
                },
                if self.ui.safe {
                    "Close"
                } else {
                    "Use this desktop"
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                [x + 18. + i as f32 * (n + 8.), y + 93., n, 40.],
                cmd,
                name,
                i == 2,
            )
        }
        if self.ui.profile.files && !self.ui.private() {
            for (i, (name, path)) in self
                .ui
                .files
                .clone()
                .into_iter()
                .take(((h - 120.) / 84.) as usize)
                .enumerate()
            {
                let y = 55. + i as f32 * 84.;
                self.hit([w - 116., y, 106., 80.], Cmd::File(path), &name);
                self.p.image("42", [w - 83., y, 40., 40.]);
                self.p
                    .text([w - 114., y + 40., 102., 35.], &name, 13., WHITE, true)
            }
        }
    }
    fn top(&mut self) {
        let (w, h) = (self.w, self.h);
        // A shallow scrim avoids a hard border across the wallpaper.
        if self.ui.profile.transparency && !self.ui.profile.contrast {
            let strength = if self.p.dark { 0.34 } else { 0.18 };
            for row in 0..h.ceil() as i32 {
                let y = row as f32;
                self.p.fill(
                    [0., y, w, 1.],
                    0.,
                    0x0b0b12,
                    strength * (1. - (y / h).powi(2)),
                )
            }
        } else {
            self.p.fill([0., 0., w, h], 0., 0x101016, 1.)
        }
        self.hit([2., 0., 44., h], Cmd::Menu, "Desktop menu");
        for row in [0., 1.] {
            for col in [0., 1.] {
                self.p.fill(
                    [16. + col * 9., (h - 16.) / 2. + row * 9., 7.5, 7.5],
                    0.6,
                    WHITE,
                    1.,
                )
            }
        }
        if w > 640. {
            let title = if self.ui.private() || self.ui.foreground.is_empty() {
                "Explorer"
            } else {
                &self.ui.foreground
            };
            self.p
                .typeface([52., 0., 97., h], title, 15., WHITE, false, 700);
        }
        if w > 1160. {
            for (i, (name, cmd)) in [
                ("Apps", Cmd::Tab(Tab::Apps)),
                ("View", Cmd::Appearance),
                ("Window", Cmd::Switch),
                ("More", Cmd::Menu),
            ]
            .into_iter()
            .enumerate()
            {
                let b = [155. + i as f32 * 66., 0., 66., h];
                self.hit(b, cmd, name);
                self.p.text(b, name, 15., WHITE, true)
            }
        }
        let t = unsafe { GetLocalTime() };
        let mut time = clock(t, self.ui.profile.hour24);
        if w > 780. {
            time = format!(
                "{} {} {}  {time}",
                DAYS[t.wDayOfWeek as usize],
                MONTHS[t.wMonth as usize - 1],
                t.wDay
            )
        }
        let inset = controls_inset(w);
        let cw = inset - 19.5;
        self.hit([w - cw, 0., cw, h], Cmd::Clock, "Date and time");
        self.p.text([w - cw, 0., cw, h], &time, 15., WHITE, true);
        if w > 500. {
            if self.ui.detached {
                self.p
                    .fill([w - inset - 17., 3., 34., h - 6.], 6., WHITE, 0.19);
            }
            self.glyph(
                [w - inset - 19.5, 0., 39., h],
                Cmd::Detached,
                "\u{e9e9}",
                "Controls",
            )
        }
        if w > 820. {
            self.glyph(
                [w - cw - 78., 0., 39., h],
                Cmd::Search,
                "\u{e721}",
                "Search apps",
            )
        }
        if w > 1160. {
            let network = if self.ui.private() || self.ui.snap.network.is_empty() {
                String::from("Network")
            } else {
                self.ui.snap.network.clone()
            };
            let b = [w - cw - 119., 0., 41., h];
            let hover = self.hit(b, open("ms-settings:network"), &network);
            let symbol = match self.ui.snap.network.as_str() {
                "Offline" | "Network" | "" => "\u{e774}",
                _ if self.ui.snap.wifi == "On" => "\u{e701}",
                _ => "\u{e839}",
            };
            self.p.text(b, symbol, 18., WHITE, true);
            let battery = &self.ui.snap.battery;
            if hover {
                self.p
                    .text([b[0] - 139., 0., 137., h], &network, 13., WHITE, true);
            } else if let Some(percent) = battery
                .trim_start_matches("⚡ ")
                .trim_end_matches('%')
                .parse::<u8>()
                .ok()
                .filter(|n| *n <= 100)
            {
                let x = b[0] - 40.;
                let y = (h - 12.) * 0.5;
                self.p.rim([x, y, 24., 12.], 3., WHITE, 0.92, 1.);
                self.p.fill([x + 25.5, y + 3., 2., 6.], 1., WHITE, 0.85);
                self.p.fill(
                    [x + 1.5, y + 1.5, 21. * percent as f32 / 100., 9.],
                    1.5,
                    if percent <= 15 { 0xff514d } else { WHITE },
                    1.,
                );
                self.p
                    .text([x - 72., 0., 68., h], battery, 13., WHITE, true);
            }
        }
    }
    fn dock(&mut self) {
        let (w, h) = (self.w, self.h);
        let n = self.ui.profile.dock_size as f32;
        let mut list = self.ui.dock_apps();
        let pitch = n + 17.;
        let gap = 24.;
        let max = ((w - 40. - gap) / pitch).floor().max(3.) as usize;
        if list.len() > max {
            list.drain(max - 2..list.len() - 2);
        }
        if list.is_empty() {
            return;
        }
        let split = list.len().saturating_sub(2);
        let width = (list.len() as f32 * pitch + 16. + if split > 0 { gap } else { 0. }).min(w);
        let start = (w - width) / 2.;
        let b = [start, h - n - 32., width, n + 23.];
        let glass = self.ui.profile.transparency && !self.ui.profile.contrast;
        if glass {
            self.p.glass(b, 21., None)
        } else {
            self.p
                .fill(b, 21., if self.p.dark { 0x17181e } else { 0xe4e7ec }, 1.)
        }
        for (i, a) in list.iter().enumerate() {
            let x =
                start + 16.5 + i as f32 * pitch + if split > 0 && i >= split { gap } else { 0. };
            let y = h - n - 21.;
            if i == split && split > 0 {
                self.p.fill(
                    [x - (pitch - n + gap) * 0.5, y, 1., n],
                    0.,
                    if self.p.dark { WHITE } else { 0x10121b },
                    0.27,
                )
            }
            let fx = &self.ui.fx;
            let slot = island::design::slot(
                i,
                list.len(),
                start,
                h,
                n,
                fx.dock_x.value,
                fx.dock_lift.value,
            );
            let hot = self.hit(slot.hit, Cmd::App(a.name.clone()), &a.name);
            let [left, top, side, _] = slot.icon;
            if !matches!(a.icon, Some(43 | 47)) {
                for (offset, alpha) in [(3., 0.07), (1.6, 0.12)] {
                    self.p.fill(
                        [left + 0.5, top + offset, side - 1., side - 1.],
                        side * 0.255,
                        0,
                        alpha,
                    );
                }
            }
            self.icon(a, left, top, side);
            let win = self.ui.windows.iter().find(|v| v.matches(&a.name));
            if self.ui.profile.indicators && win.is_some() {
                self.p.fill(
                    [x + n / 2. - 2.5, h - 18., 5., 5.],
                    2.5,
                    if self.p.dark { WHITE } else { 0x10121b },
                    1.,
                )
            }
            if hot {
                let label = if self.ui.private() {
                    &a.name
                } else {
                    win.map_or(&a.name, |v| &v.title)
                };
                let length = (label.chars().count() as f32 * 7.4 + 24.).clamp(66., 206.);
                let tx = (x + n * 0.5 - length * 0.5).clamp(1., (w - length - 2.).max(1.));
                self.p.fill(
                    [tx, 4., length, 27.],
                    10.,
                    if self.p.dark { 0x15151b } else { WHITE },
                    0.93,
                );
                self.p.text(
                    [tx + 7., 4., length - 14., 27.],
                    label,
                    13.,
                    if self.p.dark { WHITE } else { 0x14151a },
                    true,
                );
            }
        }
        let fx = &self.ui.fx;
        if glass && !fx.instant && fx.dock_lift.value > 0. {
            let lift = fx.dock_lift.value;
            let d = n + 17. + lift * 17.;
            let stretch = (fx.dock_x.velocity.abs() * 12.).min(23.);
            self.p.lens(
                [
                    fx.dock_x.value - (d + stretch) * 0.5,
                    h - 14. - d,
                    d + stretch,
                    d,
                ],
                lift,
                0.25 + stretch * 0.032,
                d * 0.37,
            );
        }
    }
    fn island(&mut self) {
        let (w, h) = (self.w, self.h);
        let r = (self.ui.profile.radius as f32).min(h / 2.);
        self.p.fill([0., 0., w, h], r, 0, 1.);
        let u = self.ui.motion.value;
        if u < 0.55 {
            self.p.alpha = (1. - u * 2.).max(0.);
            let a = self.ui.compact();
            self.hit([0., 0., w, h], Cmd::Tab(self.ui.motion.tab), "Open Island");
            if let Some(v) = a.first() {
                let c = match v.id.as_str() {
                    "record" => 0xff4747,
                    "transfer" => BLUE,
                    "media" => 0x72edb0,
                    _ => 0xffc021,
                };
                if v.id != "media"
                    || self.ui.private()
                    || (!self.p.image("art", [8., 5., 28., 28.])
                        && !self.p.image("29", [8., 5., 28., 28.]))
                {
                    self.p.fill([15., 13., 12., 12.], 6., c, 1.)
                }
                self.p
                    .text([42., 0., w - 150., 38.], &v.label, 15., WHITE, false);
                self.p
                    .text([w - 107., 0., 88., 38.], &v.detail, 15., c, true);
                if a.len() > 1 {
                    self.p.fill([w - 17., 15., 7., 7.], 4., BLUE, 1.)
                }
            }
            return;
        }
        self.p.alpha = ((u - 0.55) / 0.45).clamp(0., 1.);
        // Lay out the final grid once during expansion. Scale it into the
        // current pill so icons do not change rows mid-transition.
        if u < 1. && self.ui.countdown.is_none() {
            let (width, height) = self.ui.target_size();
            let tw = width.min(w / u);
            let th = height.min(h / u);
            self.p.transform(w / tw, h / th, 0., 0.);
            self.w = tw;
            self.h = th;
        }
        let w = self.w;
        if let Some(end) = self.ui.countdown {
            self.p
                .text([0., 15., w, 34.], "Keep this desktop?", 21., WHITE, true);
            self.p.text(
                [0., 48., w, 28.],
                &format!("Restoring Windows in {} seconds", end.saturating_sub(now())),
                15.,
                SOFT,
                true,
            );
            self.button(
                [w * 0.09, 90., w * 0.39, 42.],
                Cmd::Restore,
                "Restore Windows",
                false,
            );
            self.button(
                [w * 0.52, 90., w * 0.39, 42.],
                Cmd::Confirm,
                "Keep desktop",
                true,
            );
            return;
        }
        let tw = ((w - 52.) / 3.).min(144.);
        let fx = &self.ui.fx;
        let index = if fx.width.value == 0. {
            crate::motion::index(self.ui.motion.tab)
        } else {
            fx.tab.value
        };
        let x = w * 0.5 + (index - 1.) * tw;
        let lift = (fx.press.value + fx.tab.velocity.abs() * 96.).min(1.);
        let stretch = (fx.tab.velocity.abs() * 1600.).min(22.);
        let glass = self.ui.profile.transparency && !self.p.contrast;
        self.p
            .fill([(w - 3. * tw) * 0.5, 11., tw * 3., 44.], 22., 0x171719, 1.);
        if glass && u >= 1. && !fx.instant {
            let width = tw - 6. + stretch + lift * 8.;
            let height = 38. + lift * 14.;
            self.p.lens(
                [x - width * 0.5, 33. - height * 0.5, width, height],
                1.,
                lift,
                height * 0.5,
            );
        } else {
            self.p
                .fill([x - tw * 0.5 + 3., 14., tw - 6., 38.], 19., 0x404045, 1.);
        }

        for (i, (tab, name, g)) in [
            (Tab::Live, "Live", "\u{e9d9}"),
            (Tab::Controls, "Controls", "\u{e9e9}"),
            (Tab::Apps, "Apps", "\u{e80a}"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = (w - 3. * tw) / 2. + i as f32 * tw;
            let b = [x + 3., 14., tw - 6., 38.];
            self.hit(b, Cmd::Tab(tab), name);
            if tw > 112. {
                self.p.text(
                    [x + 14., 15., 32., 36.],
                    g,
                    19.,
                    if tab == self.ui.motion.tab {
                        0xffbd26
                    } else {
                        WHITE
                    },
                    true,
                )
            }
            self.p.text(
                [
                    x + if tw > 112. { 26. } else { 0. },
                    14.,
                    tw - if tw > 112. { 26. } else { 0. },
                    38.,
                ],
                name,
                15.,
                WHITE,
                true,
            )
        }
        if !self.ui.fx.instant && !self.ui.profile.reduced {
            self.p.alpha *=
                ((self.ui.ms.saturating_sub(self.ui.motion.changed)) as f32 / 140.).min(1.)
        }
        match self.ui.motion.tab {
            Tab::Live => self.live(),
            Tab::Controls if self.ui.customize => self.personalize(),
            Tab::Controls => self.controls(),
            Tab::Apps => self.apps(),
        }
    }
    fn slider(&mut self, b: Box4, frac: f32, cmd: Cmd, name: &str) {
        let [x, y, w, h] = b;
        let drag = self.ui.drag.as_ref().filter(|(action, _)| action == &cmd);
        let frac = drag.map_or(frac, |(_, f)| *f);
        let lift = if self.ui.fx.rail.as_ref().is_some_and(|(key, _)| key == &cmd)
            && self.ui.profile.transparency
            && !self.ui.fx.instant
        {
            self.ui.fx.rail_lift.value
        } else {
            0.
        };
        if lift > 0. {
            let width = 34. + lift * 21.;
            let height = 26. + lift * 13.;
            self.p.lens(
                [
                    x + w * frac.clamp(0., 1.) - width * 0.5,
                    y + (h - height) * 0.5,
                    width,
                    height,
                ],
                lift,
                1.,
                height * 0.5,
            );
        }
        self.hit(b, cmd, name);
        if self.layer == WING {
            let track = [x, y + h / 2. - 13., w, 26.];
            self.p.fill(
                track,
                13.,
                if self.p.dark { 0x000000 } else { 0x121625 },
                if self.p.dark { 0.34 } else { 0.12 },
            );
            self.p.rim(track, 13., WHITE, 0.38, 0.9);
            let fill = w * frac.clamp(0., 1.);
            if fill > 0. {
                self.p
                    .fill([x, track[1] + 1., fill, 26.], 13f32.min(fill / 2.), 0, 0.12);
                self.p
                    .fill([x, track[1], fill, 26.], 13f32.min(fill / 2.), WHITE, 0.98)
            }
            return;
        }
        self.p.fill([x, y + h / 2. - 3., w, 6.], 3., 0x444449, 1.);
        let end = w * frac.clamp(0., 1.);
        self.p.fill([x, y + h / 2. - 3., end, 6.], 3., WHITE, 1.);
        self.p
            .fill([x + end - 6., y + h / 2. - 6., 12., 12.], 6., WHITE, 1.)
    }
    fn personalize(&mut self) {
        let w = self.w;
        self.p.typeface(
            [32., 62., w - 64., 32.],
            "Appearance",
            21.,
            WHITE,
            false,
            600,
        );
        let pitch = (w - 60.) / 3.;
        self.p.fill([27., 103., w - 54., 42.], 21., 0x1b1b1e, 1.);
        for (i, (mode, name)) in [
            (Theme::System, "Automatic"),
            (Theme::Light, "Light"),
            (Theme::Dark, "Dark"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = [30. + i as f32 * pitch, 106., pitch, 36.];
            if self.ui.profile.theme == mode {
                self.p.component(b, Component::Neutral, true);
            }
            self.hit(b, Cmd::Mode(mode), name);
            self.p.text(b, name, 15., WHITE, true);
        }
        self.p
            .component([26., 158., w - 52., 202.], Component::IslandCard, true);
        for (i, (label, on)) in [
            "Liquid glass",
            "Dock magnification",
            "Desktop widgets",
            "Reduce motion",
        ]
        .into_iter()
        .zip(self.ui.profile.preferences())
        .enumerate()
        {
            let y = 159. + i as f32 * 50.;
            let b = [31., y, w - 62., 49.];
            let hot = self.hit(
                b,
                Cmd::Preference(i),
                &format!("{label} {}", if on { "on" } else { "off" }),
            );
            self.p
                .text([45., y, w - 164., 49.], label, 16., WHITE, false);
            if i > 0 {
                self.p.fill([44., y, w - 88., 0.75], 0., WHITE, 0.14)
            }
            let x = w - 93.;
            let slider = self.ui.fx.switches[i];
            self.p.component(
                [x, y + 11., 49., 28.],
                if on {
                    Component::SwitchOn
                } else {
                    Component::SwitchOff
                },
                true,
            );
            let lift = if self.ui.fx.instant {
                0.
            } else {
                (slider.velocity.abs() * 72. + if hot { 0.18 } else { 0. }).min(1.)
            };
            let center = x + 14. + 21. * slider.value;
            self.p
                .fill([center - 12., y + 13., 24., 24.], 12., WHITE, 1.);
            if self.ui.profile.transparency && lift > 0. {
                self.p.lens(
                    [center - 15. - lift * 5., y + 9., 30. + lift * 10., 32.],
                    lift,
                    1.,
                    16.,
                );
            }
        }
        let half = (w - 72.) * 0.5;
        self.button([31., 374., half, 40.], Cmd::Settings, "All settings", false);
        self.button(
            [w * 0.5 + 5., 374., half, 40.],
            Cmd::Tab(Tab::Controls),
            "Done",
            true,
        );
    }
    fn controls(&mut self) {
        let w = self.w;
        let col = (w - 62.) / 2.;
        let s = self.ui.snap.clone();
        for (i, (name, detail, uri)) in [
            ("Wi-Fi", s.wifi.as_str(), "ms-settings:network-wifi"),
            ("Bluetooth", s.bluetooth.as_str(), "ms-settings:bluetooth"),
            ("Focus", "", "ms-settings:quiethours"),
            ("Airplane mode", "", "ms-settings:network-airplanemode"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 26. + (i % 2) as f32 * (col + 10.);
            let y = 66. + (i / 2) as f32 * 76.;
            let b = [x, y, col, 68.];
            self.p.component(b, Component::IslandCard, true);
            self.hit(b, open(uri), &format!("{name} settings"));
            let symbol = [x + 12., y + 12., 44., 44.];
            self.p.component(
                symbol,
                match i {
                    0 | 1 if detail == "On" => Component::Radio,
                    2 => Component::Moon,
                    _ => Component::Inactive,
                },
                true,
            );
            self.p.symbol(symbol, [0, 1, 3, 2][i], WHITE);
            self.p
                .text([x + 67., y + 8., col - 70., 25.], name, 15., WHITE, false);
            let label = if detail.is_empty() {
                "Open settings".into()
            } else {
                format!("{detail}  ·  Settings")
            };
            self.p
                .text([x + 67., y + 32., col - 70., 23.], &label, 13., SOFT, false)
        }
        let b = [26., 224., w - 52., 45.];
        self.p.component(b, Component::IslandCard, true);
        if let Some(v) = self.ui.brightness {
            self.glyph(
                [30., 224., 49., 45.],
                open("ms-settings:display"),
                "\u{e706}",
                "Display settings",
            );
            self.slider(
                [88., 224., w - 189., 45.],
                v as f32 / 100.,
                Cmd::Brightness,
                "Brightness",
            );
            self.p.text(
                [w - 96., 224., 64., 45.],
                &format!("{v}%"),
                15.,
                WHITE,
                true,
            );
        } else {
            self.hit(b, open("ms-settings:display"), "Display settings");
            self.p
                .text([32., 224., 48., 45.], "\u{e706}", 21., WHITE, true);
            self.p.text(
                [84., 224., w - 116., 45.],
                "Brightness    •    Open display settings",
                14.,
                WHITE,
                false,
            );
        }
        let b = [26., 278., w - 52., 48.];
        self.p.component(b, Component::IslandCard, true);
        if let Some(v) = s.volume {
            self.glyph(
                [30., 278., 49., 48.],
                Cmd::Mute,
                if s.muted { "\u{e74f}" } else { "\u{e767}" },
                "Mute or unmute",
            );
            self.slider(
                [88., 279., w - 189., 45.],
                v as f32 / 100.,
                Cmd::Volume,
                "Volume",
            );
            self.p.text(
                [w - 96., 278., 64., 48.],
                &format!("{v}%"),
                15.,
                WHITE,
                true,
            )
        } else {
            self.button(b, open("ms-settings:sound"), "Open sound settings", false)
        }
        for (i, (name, uri, g)) in [
            ("Project", "ms-settings:display", "\u{e7f4}"),
            (
                "Lighting",
                "ms-settings:personalization-lighting",
                "\u{e765}",
            ),
            ("Power", "ms-settings:powersleep", "\u{e83f}"),
            ("Output", "ms-settings:sound", "\u{e995}"),
            ("Customize", "", "\u{e713}"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 32. + i as f32 * (w - 64.) / 5.;
            let n = (w - 64.) / 5.;
            self.p
                .fill([x + n / 2. - 23., 342., 46., 46.], 23., 0x252529, 1.);
            self.glyph(
                [x, 338., n, 54.],
                if uri.is_empty() {
                    Cmd::Appearance
                } else {
                    open(uri)
                },
                g,
                &format!("{name} settings"),
            );
            self.p.text([x, 392., n, 23.], name, 12., SOFT, true)
        }
    }
    fn live(&mut self) {
        let (w, h) = (self.w, self.h);
        if self.ui.input != Input::None && self.ui.input != Input::Search {
            let title = match self.ui.input {
                Input::Timer => "Timer • minutes followed by a name",
                Input::Folder => "Folder name",
                _ => "Download • enter an HTTPS link",
            };
            self.p
                .text([32., 80., w - 64., 40.], title, 18., WHITE, false);
            let b = [32., 134., w - 64., 50.];
            self.p.fill(b, 14., 0x262629, 1.);
            self.hit(b, Cmd::Input, title);
            self.p.text(
                [45., 134., w - 90., 50.],
                &format!("{}│", self.ui.entry),
                15.,
                WHITE,
                false,
            );
            self.button([32., 202., w - 64., 44.], Cmd::Submit, "Continue", true);
            self.p.text(
                [32., 258., w - 64., 42.],
                "Enter to confirm    •    Esc to go back",
                14.,
                SOFT,
                true,
            );
            return;
        }
        let mut y = 66.;
        if let Some(t) = self.ui.snap.track.clone()
            && !self.ui.private()
        {
            if !self.p.image("art", [30., y, 68., 68.]) {
                self.p.image("29", [30., y, 68., 68.]);
            }
            self.p
                .text([112., y + 1., w - 292., 33.], &t.title, 19., WHITE, false);
            self.p
                .text([112., y + 33., w - 292., 25.], &t.artist, 14., SOFT, false);
            for (i, (available, g, title)) in [
                (t.prev, "\u{e892}", "Previous"),
                (
                    t.toggle,
                    if t.playing { "\u{e769}" } else { "\u{e768}" },
                    "Play or pause",
                ),
                (t.next, "\u{e893}", "Next"),
            ]
            .into_iter()
            .enumerate()
            {
                if available {
                    self.glyph(
                        [w - 166. + i as f32 * 46., y + 5., 43., 54.],
                        Cmd::Media(i as u8),
                        g,
                        title,
                    )
                }
            }
            y += 72.;
            if t.length > 0 {
                self.p
                    .text([29., y, 51., 26.], &elapsed(t.pos), 12., WHITE, false);
                self.p
                    .text([w - 77., y, 52., 26.], &elapsed(t.length), 12., SOFT, true);
                if t.seek {
                    self.slider(
                        [81., y, w - 161., 26.],
                        t.pos as f32 / t.length as f32,
                        Cmd::Seek,
                        "Seek",
                    )
                }
                y += 29.
            }
        } else {
            self.p
                .text([30., y, w - 60., 35.], "Live activities", 23., WHITE, false);
            let msg = if !self.ui.status.is_empty() {
                &self.ui.status
            } else if self.ui.private() {
                "Private previews hidden"
            } else if self.ui.profile.media {
                "Media appears when a session is available"
            } else {
                "Enable media access in Settings"
            };
            self.p
                .text([30., y + 34., w - 60., 28.], msg, 14., SOFT, false);
            y += 75.
        }
        let tasks: Vec<_> = self
            .ui
            .items()
            .into_iter()
            .filter(|a| a.id != "media")
            .collect();
        let rows = ((h - y - 129.) / 45.).floor().max(1.) as usize;
        self.ui.live_page = self.ui.live_page.min(tasks.len().saturating_sub(1) / rows);
        for a in tasks.iter().skip(self.ui.live_page * rows).take(rows) {
            self.p.fill([30., y, w - 60., 1.], 0., WHITE, 0.16);
            let c = match a.id.as_str() {
                "record" => 0xff4e46,
                "transfer" => BLUE,
                _ => 0xffbd22,
            };
            self.p.fill([34., y + 18., 10., 10.], 5., c, 1.);
            self.hit(
                [25., y + 1., w - 139., 43.],
                Cmd::Activity(a.id.clone()),
                &a.label,
            );
            self.p
                .text([55., y, w * 0.39, 45.], &a.label, 15., WHITE, false);
            self.p
                .text([w * 0.5, y, w * 0.5 - 118., 45.], &a.detail, 15., c, true);
            if let Ok(id) = a.id.parse::<u64>() {
                let paused = self
                    .ui
                    .timers
                    .iter()
                    .any(|t| t.id == id && t.paused.is_some());
                self.glyph(
                    [w - 108., y, 40., 44.],
                    Cmd::Toggle(id),
                    if paused { "\u{e768}" } else { "\u{e769}" },
                    "Pause or resume",
                );
                self.glyph(
                    [w - 66., y, 40., 44.],
                    Cmd::Cancel(id),
                    "\u{e711}",
                    "Remove timer",
                )
            } else if a.id == "transfer" {
                let state = self.ui.download.as_ref().unwrap().state();
                if state < 2 {
                    self.glyph(
                        [w - 108., y, 40., 44.],
                        Cmd::Transfer(false),
                        if state == 1 { "\u{e768}" } else { "\u{e769}" },
                        "Pause or resume",
                    )
                }
                self.glyph(
                    [w - 66., y, 40., 44.],
                    Cmd::Transfer(true),
                    "\u{e711}",
                    "Cancel or dismiss",
                )
            } else if a.id == "record" {
                self.button(
                    [w - 131., y + 6., 105., 33.],
                    Cmd::Record,
                    "Stop & save",
                    false,
                )
            } else {
                self.button(
                    [w - 101., y + 6., 72., 33.],
                    Cmd::Activity(a.id.clone()),
                    "Open",
                    false,
                )
            }
            y += 45.
        }
        if tasks.is_empty() {
            self.p.text(
                [26., y, w - 52., 51.],
                if self.ui.snap.status.is_empty() {
                    "Start a timer, a focus session or a download"
                } else {
                    &self.ui.snap.status
                },
                14.,
                SOFT,
                true,
            )
        }
        let size = (w - 66.) / 4.;
        for (i, (name, cmd)) in [
            ("+ Timer", Cmd::Timer),
            ("Focus 25m", Cmd::Focus),
            ("Download", Cmd::Download),
            (
                if self.ui.snap.recording.is_some() {
                    "Stop & save"
                } else {
                    "Record"
                },
                Cmd::Record,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                [24. + i as f32 * (size + 6.), h - 123., size, 34.],
                cmd,
                name,
                false,
            )
        }
        let v = self.ui.dock_apps();
        for (i, a) in v.iter().filter(|a| a.icon != Some(0)).take(6).enumerate() {
            let x = 25. + (i as f32 + 0.5) * (w - 50.) / 6. - 21.;
            self.hit(
                [x - 4., h - 76., 50., 50.],
                Cmd::App(a.name.clone()),
                &a.name,
            );
            self.icon(a, x, h - 72., 42.)
        }
        if tasks.len() > rows {
            self.p.text(
                [32., h - 28., w - 64., 20.],
                &format!("Scroll for more   •   Page {}", self.ui.live_page + 1),
                12.,
                SOFT,
                true,
            )
        }
    }
    fn apps(&mut self) {
        let (w, h) = (self.w, self.h);
        let pack = self.ui.pack.is_some();
        let prompt = if pack {
            "Choose an icon"
        } else if self.ui.query.is_empty() {
            "Search installed apps"
        } else {
            &self.ui.query
        }
        .to_owned();
        let b = [w - 258., 61., 229., 33.];
        self.p.fill(b, 17., 0x202025, 1.);
        if !pack {
            self.hit(b, Cmd::Search, "Search installed apps");
        }
        self.p
            .text([w - 241., 61., 194., 33.], &prompt, 14., WHITE, false);
        let label = if pack {
            "All 48 icons"
        } else if self.ui.folder.is_empty() {
            "Folders"
        } else {
            &self.ui.folder
        }
        .to_string();
        self.button([29., 61., 122., 33.], Cmd::Folders, &label, false);
        let list: Vec<App> = if pack {
            PACK.iter()
                .enumerate()
                .map(|(i, n)| App {
                    name: n.to_string(),
                    target: String::new(),
                    icon: Some(i),
                })
                .collect()
        } else {
            apps::search(
                &self.ui.apps,
                &self.ui.query,
                &self.ui.profile,
                &self.ui.folder,
            )
            .into_iter()
            .cloned()
            .collect()
        };
        let cols = self
            .ui
            .profile
            .columns
            .min(((w - 50.) / 91.).floor().max(1.) as usize);
        let rows = (((h - 148.) / 89.).floor().max(1.) as usize).min(6);
        let count = cols * rows;
        self.ui.pages = list.len().div_ceil(count).max(1);
        self.ui.page = self.ui.page.min(self.ui.pages - 1);
        let dx = (w - 48.) / cols as f32;
        let dy = (h - 148.) / rows as f32;
        for (i, a) in list
            .iter()
            .skip(self.ui.page * count)
            .take(count)
            .enumerate()
        {
            let x = 24. + (i % cols) as f32 * dx;
            let y = 104. + (i / cols) as f32 * dy;
            self.hit(
                [x + 1., y, dx - 2., dy - 2.],
                if pack {
                    Cmd::Pack(a.icon.unwrap())
                } else {
                    Cmd::App(a.name.clone())
                },
                &a.name,
            );
            let n = 54f32.min(dy - 28.);
            if pack {
                self.p.image(
                    &format!("{:02}", a.icon.unwrap()),
                    [x + (dx - n) / 2., y + 4., n, n],
                );
            } else {
                self.icon(a, x + (dx - n) / 2., y + 4., n)
            }
            self.p
                .text([x, y + n + 6., dx, 22.], &a.name, 13., WHITE, true)
        }
        if list.is_empty() {
            self.p
                .text([0., 130., w, 60.], "No matching apps", 16., SOFT, true)
        }
        if self.ui.pages > 1 {
            self.glyph(
                [w / 2. - 92., h - 43., 46., 35.],
                Cmd::Page(-1),
                "\u{e76b}",
                "Previous page",
            );
            self.glyph(
                [w / 2. + 46., h - 43., 46., 35.],
                Cmd::Page(1),
                "\u{e76c}",
                "Next page",
            );
            self.p.text(
                [w / 2. - 45., h - 43., 90., 35.],
                &format!("{} / {}", self.ui.page + 1, self.ui.pages),
                13.,
                SOFT,
                true,
            )
        }
    }
    fn widgets(&mut self) {
        let t = unsafe { GetLocalTime() };
        let ink = if self.p.dark { WHITE } else { 0x111116 };
        let contrast = self.ui.profile.contrast;
        self.p.fill(
            [0., 0., 198., 184.],
            26.,
            if contrast {
                0
            } else if self.p.dark {
                0x1c1e26
            } else {
                WHITE
            },
            0.98,
        );
        let view = CalendarMonth::at(t.wYear, t.wMonth, self.ui.month);
        self.hit([10., 7., 123., 30.], Cmd::Month(0), "Back to current month");
        self.hit([134., 7., 27., 30.], Cmd::Month(-1), "Previous month");
        self.p.text([134., 7., 27., 30.], "‹", 21., ink, true);
        self.hit([163., 7., 27., 30.], Cmd::Month(1), "Next month");
        self.p.text([163., 7., 27., 30.], "›", 21., ink, true);
        let month = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][view.number - 1];
        let heading = if self.ui.month == 0 {
            month.to_uppercase()
        } else {
            format!("{} {}", MONTHS[view.number - 1], view.year)
        };
        self.p.text(
            [17., 10., 165., 28.],
            &heading,
            15.,
            if self.p.dark { 0xff7377 } else { 0xc91522 },
            false,
        );
        let days = view.days;
        let start = view.first;
        for (i, d) in ["S", "M", "T", "W", "T", "F", "S"].iter().enumerate() {
            self.p
                .text([12. + i as f32 * 25., 36., 25., 22.], d, 12., ink, true)
        }
        for day in 1..=days {
            let slot = start + day - 1;
            let x = 12. + (slot % 7) as f32 * 25.;
            let y = 60. + (slot / 7) as f32 * 19.;
            if self.ui.month == 0 && day == t.wDay {
                self.p.fill([x + 2., y - 1., 21., 21.], 11., 0xff272a, 1.)
            }
            self.p.text(
                [x, y, 25., 19.],
                &day.to_string(),
                12.,
                if self.ui.month == 0 && day == t.wDay {
                    WHITE
                } else {
                    ink
                },
                true,
            )
        }
        if self.ui.private() {
            return;
        }
        self.p
            .component([214., 0., 186., 184.], Component::Sky, self.p.dark);
        self.hit([214., 0., 186., 184.], Cmd::City, "Weather settings");
        if let Some(v) = &self.ui.weather {
            self.p
                .text([233., 11., 151., 25.], &v.place, 16., WHITE, false);
            self.p
                .text([231., 28., 156., 63.], &v.temperature, 44., WHITE, false);
            self.p.text(
                [232., 92., 42., 28.],
                if v.sunny { "☀" } else { "☁" },
                23.,
                if v.sunny { 0xffcf25 } else { WHITE },
                false,
            );
            self.p
                .text([233., 119., 154., 22.], &v.condition, 15., WHITE, false);
            self.p
                .text([233., 141., 154., 20.], &v.range, 14., WHITE, false);
            self.p.text(
                [233., 160., 153., 17.],
                if now().saturating_sub(v.observed) > 2100 {
                    "Stale · Open-Meteo"
                } else {
                    "Open-Meteo"
                },
                11.,
                0xc1dffc,
                false,
            )
        } else {
            self.p
                .text([231., 18., 153., 34.], "Weather", 19., WHITE, false);
            self.p.text(
                [231., 62., 154., 35.],
                if self.ui.profile.city.is_empty() {
                    "Set a city"
                } else {
                    "Unavailable"
                },
                18.,
                WHITE,
                false,
            );
            self.p
                .text([231., 132., 154., 30.], "Open settings", 14., WHITE, false)
        }
        let photo = [0., 202., 400., 184.];
        if self.ui.profile.widget_photo {
            if !self.p.image("photo", photo) {
                self.p.fill(photo, 24., 0x111720, 0.72);
                self.p.text(photo, "Choose a photo", 17., WHITE, true);
            }
            self.hit(photo, Cmd::Photo, "Choose a photo");
        }
    }
    fn detached(&mut self) {
        let w = self.w;
        let transparent = self.ui.profile.transparency && !self.ui.profile.contrast;
        let ink = if self.p.dark { WHITE } else { 0x08090b };
        let muted = if self.p.dark { 0xe3e5eb } else { 0x1c2029 };
        let outer = [6., 16., w - 12., self.h - 24.];
        let amount = if self.ui.fx.width.value == 0. {
            1.
        } else {
            self.ui.fx.panel.value
        };
        if amount < 1. {
            let sx = 0.68 + 0.32 * amount;
            let sy = 0.42 + 0.58 * amount;
            self.p.transform(sx, sy, self.ui.tip * (1. - sx), 0.);
            self.p.alpha = amount.sqrt();
        }
        if transparent {
            self.p.glass(outer, 34., Some(self.ui.tip))
        } else {
            self.p.fill(
                outer,
                34.,
                if self.p.dark { 0x17171e } else { 0xebedf2 },
                1.,
            )
        }
        let tile = |p: &Paint, b: Box4| {
            if transparent {
                p.component(b, Component::Tile, p.dark)
            } else {
                p.fill(
                    b,
                    20.,
                    if p.dark { WHITE } else { 0 },
                    if p.dark { 0.105 } else { 0.06 },
                )
            }
        };
        tile(self.p, [23., 34., 214., 202.]);
        let s = self.ui.snap.clone();
        for (i, (label, info, uri, on)) in [
            (
                "Wi-Fi",
                if s.wifi == "On" && !self.ui.private() {
                    s.network.as_str()
                } else {
                    &s.wifi
                },
                "ms-settings:network-wifi",
                s.wifi == "On",
            ),
            (
                "Bluetooth",
                s.bluetooth.as_str(),
                "ms-settings:bluetooth",
                s.bluetooth == "On",
            ),
            (
                "Airplane mode",
                "",
                "ms-settings:network-airplanemode",
                false,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 43. + i as f32 * 61.;
            self.hit([28., y, 204., 59.], open(uri), &format!("{label} settings"));
            self.p.component(
                [40., y + 8., 44., 44.],
                if on {
                    Component::Radio
                } else {
                    Component::Inactive
                },
                self.p.dark,
            );
            self.p.symbol([40., y + 8., 44., 44.], i as i32, WHITE);
            self.p
                .text([98., y + 5., 136., 25.], label, 18., ink, false);
            self.p.text(
                [98., y + 28., 132., 23.],
                if info.is_empty() {
                    "Open settings"
                } else {
                    info
                },
                15.,
                muted,
                false,
            )
        }
        tile(self.p, [251., 34., 196., 92.]);
        self.hit(
            [251., 34., 196., 92.],
            open("ms-settings:quiethours"),
            "Focus settings",
        );
        self.p
            .component([271., 58., 44., 44.], Component::Moon, self.p.dark);
        self.p.symbol([271., 58., 44., 44.], 3, WHITE);
        self.p
            .text([331., 55., 104., 26.], "Focus", 18., ink, false);
        self.p
            .text([331., 79., 104., 22.], "Settings", 15., muted, false);
        for (i, (g, title, uri)) in [
            (
                "\u{e765}",
                "Lighting",
                "ms-settings:personalization-lighting",
            ),
            ("\u{e7f4}", "Project", "ms-settings:display"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = [251. + i as f32 * 104., 140., 92., 96.];
            tile(self.p, b);
            self.glyph(b, open(uri), g, &format!("{title} settings"));
        }
        for (i, (name, level, cmd, uri, g)) in [
            (
                "Display",
                self.ui.brightness,
                Cmd::Brightness,
                "ms-settings:display",
                "\u{e706}",
            ),
            (
                "Sound",
                s.volume,
                Cmd::Volume,
                "ms-settings:sound",
                if s.muted { "\u{e74f}" } else { "\u{e767}" },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 253. + i as f32 * 110.;
            tile(self.p, [23., y, 424., 94.]);
            self.hit(
                [35., y + 6., 400., 32.],
                open(uri),
                &format!("{name} settings"),
            );
            self.p.text([44., y + 9., 380., 26.], name, 19., ink, false);
            self.glyph(
                [40., y + 39., 42., 40.],
                if i == 1 && level.is_some() {
                    Cmd::Mute
                } else {
                    open(uri)
                },
                g,
                name,
            );
            if let Some(value) = level {
                self.slider([91., y + 39., 338., 40.], value as f32 / 100., cmd, name)
            } else {
                self.button(
                    [91., y + 39., 338., 40.],
                    open(uri),
                    "Open Windows settings",
                    false,
                )
            }
        }
        tile(self.p, [23., 473., 424., 106.]);
        if let Some(track) = s.track
            && !self.ui.private()
        {
            if !self.p.image("art", [40., 488., 76., 76.]) {
                self.p.image("29", [40., 488., 76., 76.]);
            }
            self.p
                .text([133., 496., 152., 30.], &track.title, 18., ink, false);
            self.p
                .text([133., 525., 152., 28.], &track.artist, 16., muted, false);
            for (i, (enabled, g, name)) in [
                (track.prev, "\u{e892}", "Previous"),
                (
                    track.toggle,
                    if track.playing {
                        "\u{e769}"
                    } else {
                        "\u{e768}"
                    },
                    "Play or pause",
                ),
                (track.next, "\u{e893}", "Next"),
            ]
            .into_iter()
            .enumerate()
            {
                if enabled {
                    self.glyph(
                        [297. + i as f32 * 47., 497., 42., 58.],
                        Cmd::Media(i as u8),
                        g,
                        name,
                    )
                }
            }
        } else {
            self.button(
                [45., 504., 183., 44.],
                Cmd::Tab(Tab::Live),
                "Live activities",
                false,
            );
            self.button([242., 504., 183., 44.], Cmd::Appearance, "Customize", false)
        }
    }
}
pub fn request(i: u8) -> Request {
    match i {
        0 => Request::Previous,
        1 => Request::Toggle,
        _ => Request::Next,
    }
}
