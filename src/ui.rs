mod expanded;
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
pub const PANEL_W: f32 = 340.;
pub const PANEL_H: f32 = 414.;
const WIDE_INSET: f32 = 152.;
pub fn controls_inset(w: f32) -> f32 {
    if w > 780. { WIDE_INSET } else { 88. }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Dismiss,
    Fold,
    Zoom,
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
    pub zoomed: bool,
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
            zoomed: false,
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
        let compact = if empty { 86. } else { 236. };
        let (w, h) = if self.fx.width.value > 0. && self.countdown.is_none() {
            (self.fx.width.value, self.fx.height.value)
        } else {
            self.target_size()
        };
        let u = self.motion.value;
        (
            (compact + (w - compact) * u).min(maxw - 12.),
            (if empty {
                20. + (h - 20.) * u
            } else {
                30. + (h - 30.) * u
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
        let light = !on
            && !self.p.dark
            && self.ui.countdown.is_none()
            && matches!(self.layer, BACK | WING | PILL);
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
        let size = if b[3] >= 40. && b[2] >= 120. {
            14.
        } else if b[2] >= 110. {
            12.5
        } else {
            11.5
        };
        self.p.typeface(
            b,
            name,
            size,
            if light { 0x101117 } else { WHITE },
            true,
            if on { 600 } else { 500 },
        )
    }
    fn glyph(&mut self, b: Box4, cmd: Cmd, g: &str, title: &str) {
        self.hit(b, cmd, title);
        let glass = matches!(self.layer, WING | PILL);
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
            if glass && b[2] > 60. {
                20.
            } else if glass && b[3] <= 32. {
                14.5
            } else if glass {
                16.
            } else {
                15.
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
        let bw = 492f32.min(w - 24.);
        let x = (w - bw) / 2.;
        let y = h - 252.;
        let dark = self.p.dark;
        let ink = if dark { WHITE } else { 0x111217 };
        let muted = if dark { 0xcfd2dc } else { 0x3b3f4a };
        let card = [x, y, bw, 152.];
        let glass = self.ui.profile.transparency && !self.p.contrast;
        if glass {
            self.p.component(card, Component::Preview, dark);
            self.p.lens(card, 0.55, 0., 22.);
        } else {
            self.p
                .fill(card, 22., if dark { 0x15151b } else { WHITE }, 1.);
        }
        self.p.typeface(
            [x + 20., y + 12., bw - 40., 34.],
            if self.ui.safe {
                "Safe preview • activation paused"
            } else {
                "Island Desktop"
            },
            22.,
            ink,
            true,
            600,
        );
        self.p.text(
            [x + 14., y + 48., bw - 28., 22.],
            "Explorer, Start and Windows menus stay available.",
            13.,
            muted,
            true,
        );
        self.p.text(
            [x + 10., y + 70., bw - 20., 20.],
            if self.ui.profile.hide_taskbar {
                "Top bar + dock • Taskbar auto-hide requested • 20 s to confirm"
            } else {
                "Top bar + dock above the taskbar • 20 seconds to confirm"
            },
            12.,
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
                [x + 18. + i as f32 * (n + 8.), y + 102., n, 34.],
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
        // Subtle macOS-style top scrim for crisp legibility over bright wallpapers.
        if self.ui.profile.transparency && !self.ui.profile.contrast {
            let strength = if self.p.dark { 0.28 } else { 0.14 };
            for row in 0..h.ceil() as i32 {
                let y = row as f32;
                self.p.fill(
                    [0., y, w, 1.],
                    0.,
                    0x080910,
                    strength * (1. - (y / h).powi(2)),
                )
            }
        } else {
            self.p.fill([0., 0., w, h], 0., 0x101016, 1.)
        }
        self.hit([2., 0., 38., h], Cmd::Menu, "Desktop menu");
        for row in [0., 1.] {
            for col in [0., 1.] {
                self.p.fill(
                    [13. + col * 7., (h - 13.) / 2. + row * 7., 6., 6.],
                    0.8,
                    WHITE,
                    0.96,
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
                .typeface([42., 0., 84., h], title, 12.5, WHITE, false, 600);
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
                let b = [128. + i as f32 * 56., 0., 56., h];
                self.hit(b, cmd, name);
                self.p.typeface(b, name, 12.5, WHITE, true, 500)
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
        let cw = inset - 16.;
        self.hit([w - cw, 0., cw, h], Cmd::Clock, "Date and time");
        self.p
            .typeface([w - cw, 0., cw, h], &time, 12.5, WHITE, true, 500);
        if w > 500. {
            if self.ui.detached {
                self.p
                    .fill([w - inset - 14., 3., 28., h - 6.], 6., WHITE, 0.22);
            }
            self.glyph(
                [w - inset - 16., 0., 32., h],
                Cmd::Detached,
                "\u{e9e9}",
                "Controls",
            )
        }
        if w > 820. {
            self.glyph(
                [w - cw - 64., 0., 32., h],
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
            let b = [w - cw - 96., 0., 32., h];
            let hover = self.hit(b, open("ms-settings:network"), &network);
            let symbol = match self.ui.snap.network.as_str() {
                "Offline" | "Network" | "" => "\u{e774}",
                _ if self.ui.snap.wifi == "On" => "\u{e701}",
                _ => "\u{e839}",
            };
            self.p.typeface(b, symbol, 14., WHITE, true, 400);
            let battery = &self.ui.snap.battery;
            if hover {
                self.p
                    .typeface([b[0] - 120., 0., 118., h], &network, 11.5, WHITE, true, 500);
            } else if let Some(percent) = battery
                .trim_start_matches("⚡ ")
                .trim_end_matches('%')
                .parse::<u8>()
                .ok()
                .filter(|n| *n <= 100)
            {
                let x = b[0] - 30.;
                let y = (h - 10.) * 0.5;
                self.p.rim([x, y, 20., 10.], 2.5, WHITE, 0.88, 0.9);
                self.p.fill([x + 21., y + 2.5, 1.8, 5.], 0.8, WHITE, 0.82);
                self.p.fill(
                    [x + 1.5, y + 1.5, 17. * percent as f32 / 100., 7.],
                    1.2,
                    if percent <= 15 { 0xff514d } else { WHITE },
                    1.,
                );
                self.p
                    .typeface([x - 42., 0., 40., h], battery, 11.5, WHITE, true, 500);
            }
        }
    }
    fn dock(&mut self) {
        let (w, h) = (self.w, self.h);
        let n = self.ui.profile.dock_size as f32;
        let mut list = self.ui.dock_apps();
        // Match design/motion.h dock_slot spacing (pitch = size + 11, gap = 18).
        let pitch = n + 11.;
        let gap = 18.;
        let max = ((w - 32. - gap) / pitch).floor().max(3.) as usize;
        if list.len() > max {
            list.drain(max - 2..list.len() - 2);
        }
        if list.is_empty() {
            return;
        }
        let split = list.len().saturating_sub(2);
        let width = (list.len() as f32 * pitch + 14. + if split > 0 { gap } else { 0. }).min(w);
        let start = (w - width) / 2.;
        let b = [start, h - n - 24., width, n + 16.];
        let glass = self.ui.profile.transparency && !self.ui.profile.contrast;
        if glass {
            self.p.glass(b, 17., None)
        } else {
            self.p
                .fill(b, 17., if self.p.dark { 0x17181e } else { 0xe4e7ec }, 1.)
        }
        for (i, a) in list.iter().enumerate() {
            let x = start + 7. + pitch * (i as f32 + 0.5) - n * 0.5
                + if split > 0 && i >= split { gap } else { 0. };
            let y = h - n - 16.;
            if i == split && split > 0 {
                self.p.fill(
                    [x - (pitch - n + gap) * 0.5, y + 3., 0.85, n - 6.],
                    0.,
                    if self.p.dark { WHITE } else { 0x10121b },
                    0.22,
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
                self.p.fill(
                    [left + 0.5, top + 2.2, side - 1., side - 1.],
                    side * 0.245,
                    0,
                    if self.p.dark { 0.22 } else { 0.11 },
                );
            }
            self.icon(a, left, top, side);
            let win = self.ui.windows.iter().find(|v| v.matches(&a.name));
            if self.ui.profile.indicators && win.is_some() {
                self.p.fill(
                    [x + n / 2. - 1.75, h - 11.5, 3.5, 3.5],
                    1.75,
                    if self.p.dark { WHITE } else { 0x10121b },
                    0.92,
                )
            }
            if hot {
                let label = if self.ui.private() {
                    &a.name
                } else {
                    win.map_or(&a.name, |v| &v.title)
                };
                let length = (label.chars().count() as f32 * 6.5 + 18.).clamp(52., 180.);
                let tx = (x + n * 0.5 - length * 0.5).clamp(2., (w - length - 2.).max(2.));
                let tip = [tx, 6., length, 22.];
                self.p
                    .fill(tip, 7., if self.p.dark { 0x181920 } else { WHITE }, 0.92);
                self.p.rim(
                    tip,
                    7.,
                    if self.p.dark { WHITE } else { 0x10121b },
                    if self.p.dark { 0.14 } else { 0.08 },
                    0.65,
                );
                self.p.typeface(
                    [tx + 6., 6., length - 12., 22.],
                    label,
                    11.5,
                    if self.p.dark { WHITE } else { 0x14151a },
                    true,
                    500,
                );
            }
        }
        let fx = &self.ui.fx;
        if glass && !fx.instant && fx.dock_lift.value > 0. {
            let lift = fx.dock_lift.value;
            let d = n + 14. + lift * 13.;
            let stretch = (fx.dock_x.velocity.abs() * 10.).min(18.);
            self.p.lens(
                [
                    fx.dock_x.value - (d + stretch) * 0.5,
                    h - 10. - d,
                    d + stretch,
                    d,
                ],
                lift * 0.85,
                0.22 + stretch * 0.025,
                d * 0.36,
            );
        }
    }
    fn island(&mut self) {
        let (w, h) = (self.w, self.h);
        let u = self.ui.motion.value;
        let radius = (self.ui.profile.radius as f32 * (1. - 0.45 * u)).min(h * 0.5);
        if u < 1. || self.ui.countdown.is_some() {
            self.p.fill([0., 0., w, h], radius, 0, 1.);
            self.p.rim(
                [0.4, 0.4, w - 0.8, h - 0.8],
                (radius - 0.4).max(0.),
                WHITE,
                0.10,
                0.7,
            );
        }
        if u < 0.55 {
            self.p.alpha = (1. - u * 2.).max(0.);
            let a = self.ui.compact();
            self.hit([0., 0., w, h], Cmd::Tab(self.ui.motion.tab), "Open Island");
            if let Some(v) = a.first() {
                let c = match v.id.as_str() {
                    "record" => 0xff453a,
                    "transfer" => 0x0a84ff,
                    "media" => 0xffa726,
                    _ => 0xffb340,
                };
                if v.id != "media"
                    || self.ui.private()
                    || (!self.p.image_rounded("art", [5., 5., 20., 20.], 5.)
                        && !self.p.image_rounded("29", [5., 5., 20., 20.], 5.))
                {
                    self.p.fill([10., 10., 10., 10.], 5., c, 1.)
                }
                self.p
                    .typeface([32., 0., w - 82., h], &v.label, 12.5, WHITE, false, 500);
                if v.id == "media" && !self.ui.private() {
                    // Compact waveform bars matching Dynamic Island audio indicator.
                    let rx = w - 34.;
                    let cy = h * 0.5;
                    for (i, bh) in [5.5, 11.5, 14., 9., 6.].into_iter().enumerate() {
                        let x = rx + i as f32 * 4.;
                        self.p.fill([x, cy - bh * 0.5, 2.2, bh], 1.1, c, 0.96);
                    }
                } else {
                    self.p
                        .typeface([w - 66., 0., 54., h], &v.detail, 12., c, true, 500);
                }
                if a.len() > 1 {
                    self.p
                        .fill([w - 11., (h - 5.) * 0.5, 5., 5.], 2.5, BLUE, 1.)
                }
            }
            return;
        }
        self.p.alpha = ((u - 0.55) / 0.45).clamp(0., 1.);
        if let Some(end) = self.ui.countdown {
            self.p.typeface(
                [0., 14., w, 26.],
                "Keep this desktop?",
                16.,
                WHITE,
                true,
                600,
            );
            self.p.typeface(
                [0., 40., w, 22.],
                &format!("Restoring Windows in {} seconds", end.saturating_sub(now())),
                12.,
                SOFT,
                true,
                400,
            );
            self.button(
                [w * 0.08, 76., w * 0.40, 34.],
                Cmd::Restore,
                "Restore Windows",
                false,
            );
            self.button(
                [w * 0.52, 76., w * 0.40, 34.],
                Cmd::Confirm,
                "Keep desktop",
                true,
            );
            return;
        }
        self.expanded();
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
        let seek = cmd == Cmd::Seek;
        self.hit(b, cmd, name);
        let track_h = if seek { 3.5 } else { 18. };
        let y = y + (h - track_h) * 0.5;
        let track = [x, y, w, track_h];
        self.p.fill(
            track,
            track_h * 0.5,
            if self.p.dark { 0 } else { 0x1e2230 },
            if self.p.dark { 0.34 } else { 0.14 },
        );
        if !seek {
            self.p.rim(
                [
                    track[0] + 0.35,
                    track[1] + 0.35,
                    track[2] - 0.7,
                    track_h - 0.7,
                ],
                track_h * 0.5 - 0.35,
                WHITE,
                if self.p.dark { 0.18 } else { 0.35 },
                0.7,
            );
        }
        let fill = w * frac.clamp(0., 1.);
        if fill > 0. {
            self.p.fill(
                [x, y, fill, track_h],
                (track_h.min(fill)) * 0.5,
                if seek { self.ink() } else { WHITE },
                if seek { 0.65 } else { 0.96 },
            );
        }
        if self.layer == PILL {
            let d = if seek { 10. } else { 18. };
            let center = x + fill.clamp(d * 0.5, w - d * 0.5);
            self.p.fill(
                [center - d * 0.5, y + (track_h - d) * 0.5 + 1., d, d],
                d * 0.5,
                0,
                0.15,
            );
            self.p.fill(
                [center - d * 0.5, y + (track_h - d) * 0.5, d, d],
                d * 0.5,
                WHITE,
                1.,
            );
        }
    }
    fn widgets(&mut self) {
        let t = unsafe { GetLocalTime() };
        let ink = if self.p.dark { WHITE } else { 0x14161e };
        let glass = self.ui.profile.transparency && !self.ui.profile.contrast;
        let cal = [0., 0., 172., 162.];
        if glass {
            self.p.glass(cal, 22., None);
            self.p.fill(
                cal,
                22.,
                if self.p.dark { 0x10131c } else { WHITE },
                if self.p.dark { 0.52 } else { 0.62 },
            );
            self.p.rim(
                [0.4, 0.4, 171.2, 161.2],
                21.6,
                WHITE,
                if self.p.dark { 0.16 } else { 0.48 },
                0.75,
            );
        } else {
            self.p.fill(
                cal,
                22.,
                if self.ui.profile.contrast {
                    0
                } else if self.p.dark {
                    0x1c1e26
                } else {
                    WHITE
                },
                1.,
            );
        }
        let view = CalendarMonth::at(t.wYear, t.wMonth, self.ui.month);
        self.hit([10., 8., 106., 24.], Cmd::Month(0), "Back to current month");
        self.hit([118., 8., 22., 24.], Cmd::Month(-1), "Previous month");
        self.p
            .typeface([118., 8., 22., 24.], "‹", 15., ink, true, 500);
        self.hit([142., 8., 22., 24.], Cmd::Month(1), "Next month");
        self.p
            .typeface([142., 8., 22., 24.], "›", 15., ink, true, 500);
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
        self.p.typeface(
            [14., 9., 112., 22.],
            &heading,
            11.,
            if self.p.dark { 0xff6b6f } else { 0xd1222c },
            false,
            700,
        );
        let days = view.days;
        let start = view.first;
        for (i, d) in ["S", "M", "T", "W", "T", "F", "S"].iter().enumerate() {
            self.p.typeface(
                [10. + i as f32 * 21.7, 32., 21.7, 17.],
                d,
                10.,
                ink,
                true,
                600,
            )
        }
        for day in 1..=days {
            let slot = start + day - 1;
            let x = 10. + (slot % 7) as f32 * 21.7;
            let y = 51. + (slot / 7) as f32 * 17.5;
            if self.ui.month == 0 && day == t.wDay {
                self.p.fill([x + 1.85, y - 0.5, 18., 18.], 9., 0xff3b30, 1.)
            }
            self.p.typeface(
                [x, y, 21.7, 17.],
                &day.to_string(),
                10.5,
                if self.ui.month == 0 && day == t.wDay {
                    WHITE
                } else {
                    ink
                },
                true,
                if self.ui.month == 0 && day == t.wDay {
                    600
                } else {
                    400
                },
            )
        }
        if self.ui.private() {
            return;
        }
        let wx = [184., 0., 172., 162.];
        if glass {
            self.p.fill(
                wx,
                22.,
                if self.p.dark { 0x16294a } else { 0x2a6fb8 },
                if self.p.dark { 0.72 } else { 0.76 },
            );
            self.p.rim(
                [184.4, 0.4, 171.2, 161.2],
                21.6,
                WHITE,
                if self.p.dark { 0.20 } else { 0.40 },
                0.75,
            );
        } else {
            self.p.component(wx, Component::Sky, self.p.dark);
        }
        self.hit(wx, Cmd::City, "Weather settings");
        if let Some(v) = &self.ui.weather {
            self.p
                .typeface([199., 12., 142., 20.], &v.place, 12.5, WHITE, false, 600);
            self.p.typeface(
                [198., 28., 144., 46.],
                &v.temperature,
                34.,
                WHITE,
                false,
                300,
            );
            self.p.symbol(
                [198., 78., 24., 22.],
                if v.sunny { 38 } else { 39 },
                if v.sunny { 0xffd60a } else { WHITE },
            );
            self.p.typeface(
                [199., 102., 142., 18.],
                &v.condition,
                12.,
                WHITE,
                false,
                500,
            );
            self.p
                .typeface([199., 120., 142., 17.], &v.range, 11., 0xe4f1ff, false, 400);
            self.p.typeface(
                [199., 138., 142., 15.],
                if now().saturating_sub(v.observed) > 2100 {
                    "Stale · Open-Meteo"
                } else {
                    "Open-Meteo"
                },
                10.,
                0xb7d9fb,
                false,
                400,
            )
        } else {
            self.p
                .typeface([199., 16., 142., 26.], "Weather", 14., WHITE, false, 600);
            self.p.typeface(
                [199., 56., 142., 28.],
                if self.ui.profile.city.is_empty() {
                    "Set a city"
                } else {
                    "Unavailable"
                },
                13.,
                WHITE,
                false,
                500,
            );
            self.p.typeface(
                [199., 118., 142., 22.],
                "Open settings",
                11.5,
                0xd8ebff,
                false,
                400,
            )
        }
        let photo = [0., 174., 356., 160.];
        if self.ui.profile.widget_photo {
            if !self.p.image_rounded("photo", photo, 22.) {
                self.p.fill(photo, 22., 0x111720, 0.72);
                self.p
                    .typeface(photo, "Choose a photo", 13., WHITE, true, 500);
            } else {
                self.p.rim(
                    [0.4, 174.4, 355.2, 159.2],
                    21.6,
                    WHITE,
                    if self.p.dark { 0.16 } else { 0.35 },
                    0.75,
                );
            }
            self.hit(photo, Cmd::Photo, "Choose a photo");
        }
    }
    fn detached(&mut self) {
        let w = self.w;
        let transparent = self.ui.profile.transparency && !self.ui.profile.contrast;
        let ink = if self.p.dark { WHITE } else { 0x111218 };
        let muted = if self.p.dark { 0xb9beca } else { 0x4c5160 };
        let outer = [4., 12., w - 8., self.h - 18.];
        let amount = if self.ui.fx.width.value == 0. {
            1.
        } else {
            self.ui.fx.panel.value
        };
        if amount < 1. {
            let sx = 0.72 + 0.28 * amount;
            let sy = 0.46 + 0.54 * amount;
            self.p.transform(sx, sy, self.ui.tip * (1. - sx), 0.);
            self.p.alpha = amount.sqrt();
        }
        if transparent {
            self.p.glass(outer, 22., Some(self.ui.tip))
        } else {
            self.p.fill(
                outer,
                22.,
                if self.p.dark { 0x171a22 } else { 0xebedf2 },
                1.,
            )
        }
        let tile = |p: &Paint, b: Box4| {
            if transparent {
                p.component(b, Component::Tile, p.dark)
            } else {
                p.fill(
                    b,
                    15.,
                    if p.dark { WHITE } else { 0 },
                    if p.dark { 0.08 } else { 0.05 },
                )
            }
        };
        tile(self.p, [16., 24., 154., 136.]);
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
            ("Airplane", "", "ms-settings:network-airplanemode", false),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 30. + i as f32 * 41.5;
            self.hit([20., y, 146., 39.], open(uri), &format!("{label} settings"));
            let icon = [26., y + 5.5, 28., 28.];
            self.p.component(
                icon,
                if on {
                    Component::Radio
                } else {
                    Component::Inactive
                },
                self.p.dark,
            );
            self.p.symbol(icon, i as i32, WHITE);
            self.p
                .typeface([62., y + 4., 98., 17.], label, 12., ink, false, 600);
            self.p.typeface(
                [62., y + 19., 98., 15.],
                if info.is_empty() { "Off" } else { info },
                10.5,
                muted,
                false,
                400,
            )
        }
        tile(self.p, [180., 24., 144., 64.]);
        self.hit(
            [180., 24., 144., 64.],
            open("ms-settings:quiethours"),
            "Focus settings",
        );
        self.p
            .component([192., 42., 28., 28.], Component::Moon, self.p.dark);
        self.p.symbol([192., 42., 28., 28.], 3, WHITE);
        self.p
            .typeface([228., 40., 84., 17.], "Focus", 12., ink, false, 600);
        self.p
            .typeface([228., 56., 84., 15.], "Settings", 10.5, muted, false, 400);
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
            let b = [180. + i as f32 * 76., 98., 68., 62.];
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
            let y = 170. + i as f32 * 70.;
            tile(self.p, [16., y, 308., 60.]);
            self.hit(
                [24., y + 3., 292., 20.],
                open(uri),
                &format!("{name} settings"),
            );
            self.p
                .typeface([28., y + 6., 180., 17.], name, 11.5, ink, false, 600);
            if let Some(value) = level {
                let frac = self
                    .ui
                    .drag
                    .as_ref()
                    .filter(|(c, _)| c == &cmd)
                    .map_or(value as f32 / 100., |(_, f)| *f);
                self.p.typeface(
                    [272., y + 6., 40., 17.],
                    &format!("{:.0}%", frac * 100.),
                    11.,
                    muted,
                    true,
                    500,
                );
            }
            self.glyph(
                [24., y + 27., 26., 24.],
                if i == 1 && level.is_some() {
                    Cmd::Mute
                } else {
                    open(uri)
                },
                g,
                name,
            );
            if let Some(value) = level {
                self.slider([56., y + 27., 254., 24.], value as f32 / 100., cmd, name)
            } else {
                self.button(
                    [56., y + 26., 254., 26.],
                    open(uri),
                    "Open Windows settings",
                    false,
                )
            }
        }
        tile(self.p, [16., 312., 308., 78.]);
        if let Some(track) = s.track
            && !self.ui.private()
        {
            if !self.p.image_rounded("art", [28., 325., 52., 52.], 10.) {
                self.p.image_rounded("29", [28., 325., 52., 52.], 10.);
            }
            self.p
                .typeface([90., 333., 122., 20.], &track.title, 13., ink, false, 600);
            self.p.typeface(
                [90., 352., 122., 18.],
                &track.artist,
                11.5,
                muted,
                false,
                400,
            );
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
                        [216. + i as f32 * 34., 334., 32., 34.],
                        Cmd::Media(i as u8),
                        g,
                        name,
                    )
                }
            }
        } else {
            self.button(
                [30., 336., 134., 32.],
                Cmd::Tab(Tab::Live),
                "Live activities",
                false,
            );
            self.button([176., 336., 134., 32.], Cmd::Appearance, "Customize", false)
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
