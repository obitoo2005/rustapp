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
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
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
    pub profile: Profile,
    pub motion: Motion,
    pub snap: Snapshot,
    pub apps: Vec<App>,
    pub windows: Vec<Window>,
    pub timers: Vec<Timer>,
    pub download: Option<Download>,
    pub hits: [Vec<Hit>; 5],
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
    pub weather: String,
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
            weather: String::new(),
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
        let compact = if empty { 136. } else { 304. };
        let (w, h) = if self.countdown.is_some() {
            (488., 154.)
        } else {
            match self.motion.tab {
                Tab::Live => (552., 418.),
                Tab::Controls => (504., 444.),
                Tab::Apps => (self.profile.width as f32, 710.),
            }
        };
        let u = self.motion.value;
        (
            (compact + (w - compact) * u).min(maxw - 12.),
            (38. + (h - 38.) * u).min(maxh - 8.),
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
            _ => c.widgets(),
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
        } else if hot {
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
        self.p
            .fill(b, b[3] / 2., if on { 0x0579ef } else { 0x29292e }, 1.);
        self.hit(b, cmd, name);
        self.p.text(b, name, 14., WHITE, true)
    }
    fn glyph(&mut self, b: Box4, cmd: Cmd, g: &str, title: &str) {
        self.hit(b, cmd, title);
        self.p.text(b, g, 19., WHITE, true)
    }
    fn icon(&mut self, a: &App, x: f32, y: f32, n: f32) {
        let key = self
            .ui
            .profile
            .icons
            .get(&a.name)
            .map(|id| *id as usize)
            .or(a.icon);
        if key.is_none_or(|id| !self.p.image(&format!("{id:02}"), [x, y, n, n])) {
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
        self.p.fill([x, y, bw, 152.], 30., 0x101014, 0.94);
        self.p.text(
            [x + 20., y + 8., bw - 40., 30.],
            if self.ui.safe {
                "Safe preview • activation paused"
            } else {
                "Island Desktop    /    Preview"
            },
            18.,
            WHITE,
            true,
        );
        self.p.text(
            [x + 14., y + 36., bw - 28., 23.],
            "Explorer, Start, taskbar and system menus stay available.",
            14.,
            SOFT,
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
            SOFT,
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
            (Cmd::Settings, "Settings"),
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
        self.p.fill(
            [0., 0., w, h],
            0.,
            0x0b0b12,
            if self.ui.profile.transparency && !self.ui.profile.contrast {
                0.42
            } else {
                1.
            },
        );
        self.glyph([2., 0., 39., h], Cmd::Menu, "\u{e782}", "Desktop menu");
        if w > 640. {
            let title = if self.ui.private() || self.ui.foreground.is_empty() {
                "Desktop"
            } else {
                &self.ui.foreground
            };
            self.p.text([45., 0., 109., h], title, 14., WHITE, false);
        }
        if w > 990. {
            for (i, (name, cmd)) in [
                ("Apps", Cmd::Tab(Tab::Apps)),
                ("Window", Cmd::Switch),
                ("More", Cmd::Menu),
            ]
            .into_iter()
            .enumerate()
            {
                let b = [155. + i as f32 * 66., 0., 66., h];
                self.hit(b, cmd, name);
                self.p.text(b, name, 13., WHITE, true)
            }
        }
        let t = unsafe { GetLocalTime() };
        let mut time = clock(t, self.ui.profile.hour24);
        if w > 780. {
            time = format!("{} {}  {time}", DAYS[t.wDayOfWeek as usize], t.wDay)
        }
        let cw = if w > 780. { 154. } else { 80. };
        self.hit([w - cw, 0., cw, h], Cmd::Clock, "Date and time");
        self.p.text([w - cw, 0., cw, h], &time, 14., WHITE, true);
        if w > 500. {
            self.glyph(
                [w - cw - 39., 0., 39., h],
                Cmd::Tab(Tab::Controls),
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
        if w > 1060. {
            let b = [w - cw - 208., 0., 130., h];
            self.hit(b, open("ms-settings:network"), "Network settings");
            self.p.text(
                b,
                if self.ui.private() {
                    "Network"
                } else {
                    &self.ui.snap.network
                },
                13.,
                WHITE,
                true,
            );
            self.p.text(
                [w - cw - 279., 0., 70., h],
                &self.ui.snap.battery,
                14.,
                WHITE,
                true,
            )
        }
    }
    fn dock(&mut self) {
        let (w, h) = (self.w, self.h);
        let n = self.ui.profile.dock_size as f32;
        let mut list = self.ui.dock_apps();
        let max = ((w - 24.) / (n + 10.)).floor().max(3.) as usize;
        if list.len() > max {
            list.drain(max - 2..list.len() - 2);
        }
        let width = (list.len() as f32 * (n + 10.) + 18.).min(w);
        let start = (w - width) / 2.;
        self.p.fill(
            [start, h - n - 19., width, n + 16.],
            19.,
            if self.ui.profile.contrast {
                0
            } else {
                0x30323e
            },
            if self.ui.profile.transparency && !self.ui.profile.contrast {
                0.58
            } else {
                1.
            },
        );
        for (i, a) in list.iter().enumerate() {
            let x = start + 13. + i as f32 * (n + 10.);
            let y = h - n - 12.;
            if i + 2 == list.len() {
                self.p.fill([x - 5., y + 2., 1., n - 4.], 0., WHITE, 0.32)
            }
            let hot = self.hit(
                [x - 4., y - 5., n + 8., n + 13.],
                Cmd::App(a.name.clone()),
                &a.name,
            );
            let mag = if hot && self.ui.profile.magnify && !self.ui.profile.reduced {
                6.
            } else {
                0.
            };
            self.icon(a, x - mag / 2., y - mag, n + mag);
            let win = self.ui.windows.iter().find(|v| v.matches(&a.name));
            if self.ui.profile.indicators && win.is_some() {
                self.p
                    .fill([x + n / 2. - 3., h - 10., 6., 4.], 2., WHITE, 1.)
            }
            if hot {
                let label = if self.ui.private() {
                    &a.name
                } else {
                    win.map_or(&a.name, |v| &v.title)
                };
                let tx = (x + n / 2. - 100.).clamp(1., (w - 202.).max(1.));
                self.p.fill([tx, 0., 200., 28.], 10., 0, 0.95);
                self.p
                    .text([tx + 7., 0., 186., 28.], label, 13., WHITE, true);
            }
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
                if v.id != "media" || self.ui.private() || !self.p.image("art", [10., 6., 26., 26.])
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
            } else {
                self.p.fill([w / 2. - 17., 17., 34., 4.], 2., 0x39393d, 1.)
            }
            return;
        }
        self.p.alpha = ((u - 0.55) / 0.45).clamp(0., 1.);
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
            if self.ui.motion.tab == tab {
                self.p.fill(b, 19., 0x272729, 1.)
            }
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
        if !self.ui.profile.reduced {
            self.p.alpha *=
                ((self.ui.ms.saturating_sub(self.ui.motion.changed)) as f32 / 140.).min(1.)
        }
        match self.ui.motion.tab {
            Tab::Live => self.live(),
            Tab::Controls => self.controls(),
            Tab::Apps => self.apps(),
        }
    }
    fn slider(&mut self, b: Box4, frac: f32, cmd: Cmd, name: &str) {
        let [x, y, w, h] = b;
        self.hit(b, cmd, name);
        self.p.fill([x, y + h / 2. - 3., w, 6.], 3., 0x444449, 1.);
        let end = w * frac.clamp(0., 1.);
        self.p.fill([x, y + h / 2. - 3., end, 6.], 3., WHITE, 1.);
        self.p
            .fill([x + end - 6., y + h / 2. - 6., 12., 12.], 6., WHITE, 1.)
    }
    fn controls(&mut self) {
        let w = self.w;
        let col = (w - 62.) / 2.;
        let s = self.ui.snap.clone();
        for (i, (name, detail, uri, g, c)) in [
            (
                "Wi-Fi",
                s.wifi.as_str(),
                "ms-settings:network-wifi",
                "\u{e701}",
                0x018bfa,
            ),
            (
                "Bluetooth",
                s.bluetooth.as_str(),
                "ms-settings:bluetooth",
                "\u{e702}",
                0x018bfa,
            ),
            ("Focus", "", "ms-settings:quiethours", "\u{e708}", 0x6861f4),
            (
                "Airplane mode",
                "",
                "ms-settings:network-airplanemode",
                "\u{e709}",
                0x626269,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 26. + (i % 2) as f32 * (col + 10.);
            let y = 66. + (i / 2) as f32 * 76.;
            let b = [x, y, col, 68.];
            self.p.fill(b, 18., 0x1b1b1e, 1.);
            self.hit(b, open(uri), &format!("{name} settings"));
            self.p.fill([x + 12., y + 12., 44., 44.], 22., c, 1.);
            self.p
                .text([x + 12., y + 12., 44., 44.], g, 21., WHITE, true);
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
        self.p.fill(b, 16., 0x1c1c1f, 1.);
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
        let b = [26., 278., w - 52., 48.];
        self.p.fill(b, 16., 0x1c1c1f, 1.);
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
            ("Settings", "", "\u{e713}"),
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
                    Cmd::Settings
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
                self.p.image("28", [30., y, 68., 68.]);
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
        self.p.fill([0., 0., self.w, 110.], 24., 0x16151b, 0.85);
        self.p.text(
            [18., 7., self.w - 36., 31.],
            DAYS[t.wDayOfWeek as usize],
            16.,
            0xff8b63,
            false,
        );
        self.p.text(
            [18., 34., self.w - 36., 61.],
            &format!("{} {}", t.wDay, MONTHS[t.wMonth as usize - 1]),
            39.,
            WHITE,
            false,
        );
        self.hit([0., 0., self.w, 110.], Cmd::Clock, "Date and time");
        if !self.ui.private() {
            self.p.fill([0., 120., self.w, 97.], 24., 0x17263e, 0.87);
            self.hit([0., 120., self.w, 97.], Cmd::Settings, "Weather settings");
            self.p.text(
                [17., 128., self.w - 34., 50.],
                if self.ui.weather.is_empty() {
                    "Set a city"
                } else {
                    &self.ui.weather
                },
                20.,
                WHITE,
                false,
            );
            self.p.text(
                [17., 175., self.w - 34., 30.],
                "Weather   /   Open-Meteo",
                12.,
                SOFT,
                false,
            );
            if self.ui.profile.widget_photo {
                self.p.image("photo", [0., 228., self.w, 142.]);
            }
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
