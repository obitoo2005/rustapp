#![windows_subsystem = "windows"]
#[cfg(test)]
mod fixtures;

mod apps;
mod motion;
mod platform;
mod settings;
mod ui;
use island::{
    bundle, home,
    model::*,
    now,
    paint::*,
    providers::{Request, Service},
    read,
    recovery::*,
    save,
    transfer::{Download, weather},
};
use platform::*;
use settings::{Event, Settings, alert, confirm};
use std::{
    path::PathBuf,
    process::Child,
    sync::mpsc::{self, Receiver, SyncSender},
    time::Instant,
};
use ui::*;
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, SystemInformation::GetLocalTime},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::*,
};

enum Incoming {
    Image(String, Pixels),
    Imported(bool, Pixels),
    Apps(Vec<apps::App>),
    Weather(String, Option<island::transfer::Forecast>),
    Brightness(Option<u32>),
    Files(Vec<(String, String)>),
    Error(String),
    Ready,
}
fn assets() -> PathBuf {
    bundle().join("assets")
}
fn load_images(tx: SyncSender<Incoming>, custom: bool, coast: bool) {
    std::thread::spawn(move || {
        let key = if custom {
            "custom"
        } else if coast {
            "coast"
        } else {
            "wave"
        };
        let path = if custom {
            home().join("wallpaper.jpg")
        } else {
            assets().join(format!("{key}.png"))
        };
        if let Some(img) = Pixels::file(&path, 1920) {
            let _ = tx.send(Incoming::Image(key.into(), img));
        }
        if let Some(img) = Pixels::file(&assets().join("calendar-face.png"), 128) {
            let _ = tx.send(Incoming::Image("calendar-face".into(), img));
        }
        for n in 0..48 {
            let key = format!("{n:02}");
            if let Some(img) = Pixels::file(&assets().join(format!("{key}.png")), 128) {
                let _ = tx.send(Incoming::Image(key, img));
            }
        }
        if let Some(img) = Pixels::file(&home().join("photo.jpg"), 880)
            .or_else(|| Pixels::file(&assets().join("photo.png"), 880))
        {
            let _ = tx.send(Incoming::Image("photo".into(), img.rounded(0.13)));
        }
        let _ = tx.send(Incoming::Ready);
    });
}
struct Desktop {
    h: [HWND; 6],
    settings: Settings,
    ui: Ui,
    paint: Paint,
    shell: Shell,
    service: Service,
    guard: Option<Child>,
    tx: SyncSender<Incoming>,
    rx: Receiver<Incoming>,
    start: Instant,
    screen: Screen,
    scale: f32,
    bar: [RECT; 2],
    dirty: [bool; 6],
    last: u64,
    previous: HWND,
    down: Option<(usize, Hit)>,
    done: bool,
    full: bool,
    ready: bool,
    folded_dock: bool,
    search_next: u64,
    weather_next: u64,
    animation: bool,
    clock: FrameClock,
    system_reduced: bool,
    folder_app: String,
    held_key: bool,
    thumbnail: Option<Preview>,
    bright_next: u64,
}
impl Desktop {
    fn new() -> Result<Self> {
        let (profile, broken) = settings::load();
        let screen = display(profile.monitor);
        let mut ui = Ui::new(profile);
        ui.windows_dark = windows_dark();
        ui.safe = failed() >= 3 || broken;
        ui.custom =
            home().join("wallpaper.jpg").is_file() && read::<bool>("custom.json") == Some(true);
        ui.timers = read("timers.json").unwrap_or_default();
        ui.pins = read("priority.json").unwrap_or_default();
        let paint = Paint::new()?;
        let h = create()?;
        let settings = Settings::new(screen.scale);
        let shell = Shell {
            bars: [h[0], h[1]],
            screen: screen.bounds,
            heights: [0; 2],
        };
        let (tx, rx) = mpsc::sync_channel(64);
        let service = Service::start(ui.profile.clone());
        let mut d = Self {
            h,
            settings,
            ui,
            paint,
            shell,
            service,
            guard: None,
            tx,
            rx,
            start: Instant::now(),
            screen,
            scale: 1.,
            bar: Default::default(),
            dirty: [true; 6],
            last: 0,
            previous: HWND(0),
            down: None,
            done: false,
            full: false,
            ready: false,
            folded_dock: false,
            search_next: 0,
            weather_next: 0,
            animation: false,
            clock: FrameClock::new(),
            system_reduced: false,
            folder_app: String::new(),
            held_key: false,
            thumbnail: None,
            bright_next: 0,
        };
        d.owner(true);
        d.layout()?;
        d.load();
        d.draw()?;
        foreground(h[BACK]);
        for i in [WIDGET, TOP, DOCK, PILL] {
            if d.visible(i) {
                unsafe {
                    SetWindowPos(
                        h[i],
                        HWND_TOP,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    )?;
                }
            }
        }
        if broken || std::env::args().any(|x| x == "--settings") {
            d.settings.show(&d.ui.profile)
        }
        unsafe {
            SetTimer(h[0], 1, 65, None);
        }
        Ok(d)
    }
    fn load(&mut self) {
        load_images(self.tx.clone(), self.ui.custom, self.ui.profile.coast);
        self.weather_next = 0;
        self.search_next = 0;
    }
    fn send(&self, r: Request) {
        let _ = self.service.tx.try_send(r);
    }
    fn save(&mut self) {
        self.settings.theme(&self.ui.profile);
        if !settings::persist(&self.ui.profile) {
            self.ui.status = "Unable to save profile".into()
        }
        self.dirty = [true; 6]
    }
    fn owner(&self, preview: bool) {
        for i in [TOP, DOCK, WIDGET, PILL, WING] {
            unsafe {
                SetWindowLongPtrW(
                    self.h[i],
                    GWLP_HWNDPARENT,
                    if preview { self.h[BACK].0 } else { 0 },
                );
            }
        }
    }
    fn layout(&mut self) -> Result<()> {
        self.screen = display(self.ui.profile.monitor);
        let r = self.screen.work;
        let mw = (r.right - r.left) as f32;
        let mh = (r.bottom - r.top) as f32;
        if mw < 320. || mh < 360. {
            return Err(E_FAIL.into());
        }
        self.system_reduced = motion_disabled();
        self.scale = (self.screen.scale * self.ui.profile.scale as f32 / 100.)
            .min(mw / 444.)
            .min(mh / 536.);
        self.shell.screen = self.screen.bounds;
        self.shell.heights = [
            (28. * self.scale).ceil() as i32,
            ((self.ui.profile.dock_size + 18) as f32 * self.scale).ceil() as i32,
        ];
        if self.ui.active {
            for i in 0..2 {
                self.bar[i] = self.shell.reserve(i)?
            }
        } else {
            self.bar = [
                RECT {
                    bottom: r.top + self.shell.heights[0],
                    ..r
                },
                RECT {
                    top: r.bottom - self.shell.heights[1],
                    ..r
                },
            ];
        }
        self.dirty = [true; 6];
        Ok(())
    }
    fn geometry(&self, i: usize) -> (i32, i32, i32, i32, f32) {
        let scale = self.scale;
        let r = self.screen.work;
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        match i {
            BACK => (r.left, r.top, w, h, scale),
            TOP | DOCK => {
                let b = self.bar[i];
                let above = if i == DOCK { (68. * scale) as i32 } else { 0 };
                (
                    b.left,
                    b.top - above,
                    b.right - b.left,
                    b.bottom - b.top + above,
                    scale,
                )
            }
            PILL => {
                let b = self.bar[0];
                let xscale = scale
                    .min((r.bottom - b.top - 12) as f32 / 622.)
                    .min(w as f32 / 456.);
                let (pw, ph) = self
                    .ui
                    .size(w as f32 / xscale, (r.bottom - b.top) as f32 / xscale);
                let (pw, ph) = ((pw * xscale).round() as i32, (ph * xscale).round() as i32);
                let x = (r.left + (w - pw) / 2 + (self.ui.profile.offset as f32 * xscale) as i32)
                    .clamp(r.left, (r.right - pw).max(r.left));
                (x, b.top + (5. * xscale) as i32, pw, ph, xscale)
            }
            WING => {
                let s = scale
                    .min((r.bottom - self.bar[0].bottom - 4).max(1) as f32 / PANEL_H)
                    .min((w - 16) as f32 / PANEL_W);
                let width = (PANEL_W * s).round() as i32;
                (
                    r.right - width - (8. * s).round() as i32,
                    self.bar[0].bottom + 1,
                    width,
                    (PANEL_H * s).round() as i32,
                    s,
                )
            }
            _ => {
                let s = (scale * self.ui.profile.widget_size as f32 / 100.)
                    .min((w - 48) as f32 / 356.)
                    .min((h - 100) as f32 / 334.);
                let width = (356. * s) as i32;
                (
                    if self.ui.profile.right_widgets {
                        r.right - width - 20
                    } else {
                        r.left + 20
                    },
                    self.bar[0].bottom + 18,
                    width,
                    (334. * s) as i32,
                    s,
                )
            }
        }
    }
    fn visible(&self, i: usize) -> bool {
        if self.ui.locked {
            return false;
        }
        if i == BACK {
            return !self.ui.active;
        }
        if i == WING {
            return (self.ui.detached || self.ui.fx.panel.value > 0.)
                && self.ui.countdown.is_none();
        }
        if i == WIDGET {
            return self.ui.profile.widgets && (!self.ui.active || self.ui.foreground.is_empty());
        }
        if self.full
            && self.ui.active
            && self.ui.profile.fullscreen
            && self.ui.countdown.is_none()
            && !self.ui.motion.expanded
        {
            return false;
        }
        i != DOCK || !self.folded_dock
    }
    fn draw(&mut self) -> Result<()> {
        for i in [BACK, WIDGET, TOP, DOCK, PILL, WING] {
            if !self.dirty[i] {
                continue;
            }
            self.dirty[i] = false;
            let h = self.h[i];
            if !self.visible(i) {
                show(h, false);
                continue;
            }
            let (x, y, w, height, s) = self.geometry(i);
            if matches!(i, DOCK | WING | PILL) {
                let r = if self.ui.active {
                    self.screen.bounds
                } else {
                    self.screen.work
                };
                let p = cursor();
                self.paint.view = View {
                    origin: [x - r.left, y - r.top],
                    screen: [r.right - r.left, r.bottom - r.top],
                    scale: s,
                    over_desktop: !self.ui.active
                        || (self.ui.profile.wallpaper && self.ui.foreground.is_empty()),
                    pointer: (self.ui.profile.reflections
                        && !self.ui.profile.reduced
                        && !self.system_reduced
                        && inside(rect(h), p))
                    .then_some([(p.x - x) as f32 / s, (p.y - y) as f32 / s]),
                };
            }
            if i == WING {
                let bar = self.bar[0];
                let anchor = bar.right as f32
                    - controls_inset((bar.right - bar.left) as f32 / self.scale) * self.scale;
                self.ui.tip = ((anchor - x as f32) / s).clamp(56., PANEL_W - 56.);
            }
            let frame = self.paint.begin(w, height, s)?;
            let contrast = self.ui.profile.contrast;
            self.ui.profile.contrast |= high_contrast();
            self.ui.fx.instant = self.system_reduced || self.ui.profile.reduced;
            self.ui
                .draw(&mut self.paint, i, w as f32 / s, height as f32 / s);
            self.ui.profile.contrast = contrast;
            self.paint.end(&frame)?;
            frame.present(h, x, y)?;
            unsafe {
                let z = if self.ui.active && i != WIDGET {
                    HWND_TOPMOST
                } else {
                    HWND_TOP
                };
                let mut flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
                if !self.ui.active && IsWindowVisible(h).as_bool() && i != WING {
                    flags |= SWP_NOZORDER
                }
                SetWindowPos(h, z, 0, 0, 0, 0, flags)?;
            }
        }
        Ok(())
    }
    fn activate(&mut self) {
        if self.ui.safe || self.ui.active || !self.ready {
            return;
        }
        self.close();
        let pic = if self.ui.custom {
            home().join("wallpaper.jpg")
        } else {
            assets().join(format!("{}.png", self.ui.picture()))
        };
        let path = pic.to_string_lossy();
        let p = &self.ui.profile;
        let picture = (p.wallpaper && pic.is_file()).then_some(path.as_ref());
        let result = self
            .shell
            .plan(picture, p.hide_taskbar, p.recovery_key)
            .and_then(|steps| self.shell.activate(steps));
        match result {
            Ok(child) => {
                self.guard = Some(child);
                self.owner(false);
                self.ui.active = true;
                self.ui.countdown = Some(now() + 20);
                self.ui.motion.show(true, self.ui.ms);
                self.down = None;
                if self.layout().is_err() {
                    self.restore()
                }
                self.animate(true);
            }
            Err(_) => {
                self.restore();
                mark_failure();
                self.ui.safe = failed() >= 3;
                alert(
                    self.h[BACK],
                    "Activation failed. Check the recovery shortcut, display and restore.exe. Windows settings have been checked for rollback.",
                )
            }
        }
    }
    fn restore(&mut self) {
        if self.shell.restore().is_err() {
            self.ui.safe = true;
            alert(
                self.h[TOP],
                "Restore incomplete. Reconnect the display and run restore.exe. The recovery journal was kept.",
            )
        }
        if let Some(mut child) = self.guard.take()
            && !home().join("recovery.json").exists()
        {
            let _ = child.wait();
        }
        self.ui.active = false;
        self.owner(true);
        self.ui.countdown = None;
        self.full = false;
        self.close();
        self.paint.release("wave");
        self.paint.release("coast");
        self.load();
        for i in [TOP, DOCK, PILL, WING] {
            unsafe {
                let _ = SetWindowPos(
                    self.h[i],
                    HWND_NOTOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
        let _ = self.layout();
    }
    fn close(&mut self) {
        if self.ui.detached {
            self.dirty[TOP] = true;
        }
        self.ui.detached = false;
        self.ui.fx.scrub = None;
        self.dirty[WING] = true;
        self.ui.motion.show(false, self.ui.ms);
        self.ui.input = Input::None;
        self.ui.focus = None;
        self.held_key = false;
        self.ui.pack = None;
        self.ui.entry.clear();
        if unsafe { GetForegroundWindow() } == self.h[PILL] && self.previous.0 != 0 {
            unsafe {
                let _ = SetForegroundWindow(self.previous);
            }
        }
        self.animate(true)
    }
    fn animate(&mut self, on: bool) {
        if self.animation == on {
            return;
        }
        if on {
            self.clock.start();
        }
        self.animation = on;
    }
    fn select(&mut self, t: Tab, keyboard: bool) {
        if self.ui.motion.tab != t || self.ui.customize {
            self.ui.zoomed = false;
        }
        self.ui.customize = false;
        if self.ui.detached {
            self.dirty[TOP] = true;
        }
        self.ui.detached = false;
        self.ui.fx.scrub = None;
        self.dirty[WING] = true;
        if t == Tab::Controls && now() >= self.bright_next {
            self.brightness(None)
        }
        self.ui.motion.select(t, self.ui.ms);
        self.ui.focus = None;
        self.ui.input = Input::None;
        self.held_key = keyboard && !inside(rect(self.h[PILL]), cursor());
        if keyboard {
            self.ui.motion.dwell = None;
            foreground(self.h[PILL])
        }
        self.dirty[PILL] = true;
        self.animate(true)
    }
    fn index(&mut self) {
        let tx = self.tx.clone();
        let files = self.ui.profile.files;
        std::thread::spawn(move || {
            let list = apps::index();
            let icons: Vec<_> = list
                .iter()
                .filter(|a| a.icon.is_none())
                .take(128)
                .map(|a| a.target.clone())
                .collect();
            let _ = tx.send(Incoming::Apps(list));
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            for path in icons {
                if let Some(img) = Pixels::shell(&path) {
                    let _ = tx.send(Incoming::Image(path, img));
                }
            }
            unsafe {
                CoUninitialize();
            }
            if files && let Some(root) = std::env::var_os("USERPROFILE") {
                let paths = std::fs::read_dir(PathBuf::from(root).join("Desktop"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|x| x.to_str())
                            .is_some_and(|x| {
                                ["txt", "pdf", "png", "jpg", "docx", "xlsx"].contains(&x)
                            })
                    })
                    .take(32)
                    .map(|e| {
                        (
                            e.file_name().to_string_lossy().into_owned(),
                            e.path().to_string_lossy().into_owned(),
                        )
                    })
                    .collect();
                let _ = tx.send(Incoming::Files(paths));
            }
        });
    }
    fn events(&mut self) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Incoming::Imported(photo, img) => {
                    if photo {
                        self.paint.insert("photo", img).ok();
                        self.ui.profile.widget_photo = true;
                        self.ui.profile.widgets = true;
                        self.save()
                    } else {
                        self.paint.insert("custom", img).ok();
                        self.ui.custom = true;
                        let _ = save("custom.json", &true);
                    }
                }
                Incoming::Image(key, img) => {
                    if matches!(key.as_str(), "wave" | "coast" | "custom")
                        && key != self.ui.picture()
                    {
                        continue;
                    }
                    let _ = self.paint.insert(&key, img);
                    if key.starts_with("shell:") {
                        self.dirty[DOCK] = true;
                        self.dirty[PILL] = true;
                        continue;
                    }
                }
                Incoming::Apps(list) => {
                    for old in &self.ui.apps {
                        if old.icon.is_none() && !list.iter().any(|v| v.target == old.target) {
                            self.paint.release(&old.target)
                        }
                    }
                    self.ui.apps = list
                }
                Incoming::Brightness(v) => {
                    self.ui.brightness = v;
                    self.dirty[PILL] = true;
                    self.dirty[WING] = true;
                    continue;
                }
                Incoming::Weather(city, value) => {
                    if city == self.ui.profile.city && value.is_some() {
                        self.ui.weather = value
                    }
                }
                Incoming::Files(list) => self.ui.files = list,
                Incoming::Error(msg) => alert(self.settings.h, &msg),
                Incoming::Ready => self.ready = true,
            }
            self.dirty = [true; 6]
        }
        while let Ok(s) = self.service.rx.try_recv() {
            if self.ui.locked {
                continue;
            }
            if let Some(img) = s.art {
                let _ = self.paint.insert("art", img);
            } else if self.ui.snap.track.as_ref().map(|x| &x.title)
                != s.state.track.as_ref().map(|x| &x.title)
            {
                self.paint.release("art")
            }
            if self.ui.snap.network != s.state.network
                || self.ui.snap.battery != s.state.battery
                || self.ui.snap.wifi != s.state.wifi
            {
                self.dirty[TOP] = true
            }
            self.ui.snap = s.state;
            if self.ui.private() || !self.ui.profile.media {
                self.ui.snap.track = None;
                self.ui.snap.notices.clear();
                self.paint.release("art");
            }
            self.dirty[WING] = self.ui.detached;
            self.dirty[PILL] = true
        }
    }
    fn brightness(&mut self, value: Option<u32>) {
        self.bright_next = now() + 30;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Incoming::Brightness(apps::brightness(value)));
        });
    }
    fn second(&mut self, ts: u64) {
        let t = unsafe { GetLocalTime() };
        self.ui.quiet = self.ui.profile.quiet(t.wHour as u32);
        if self.last / 86400 != ts / 86400
            || (t.wHour == 0 && t.wMinute == 0 && self.last / 60 != ts / 60)
        {
            self.dirty[DOCK] = true;
        }
        if self.last / 60 != ts / 60 {
            self.dirty[TOP] = true;
            self.dirty[WIDGET] = true
        }
        self.last = ts;
        if self
            .guard
            .as_mut()
            .is_some_and(|p| p.try_wait().ok().flatten().is_some())
        {
            self.restore()
        }
        if let Some(deadline) = self.ui.countdown {
            self.dirty[PILL] = true;
            if ts >= deadline {
                self.restore();
                return;
            }
        }
        if self.ui.locked {
            return;
        }
        if ts >= self.search_next {
            self.search_next = ts + 180;
            self.index()
        }
        if (self.ui.detached || (self.ui.motion.expanded && self.ui.motion.tab == Tab::Controls))
            && ts >= self.bright_next
        {
            self.brightness(None)
        }
        if ts >= self.weather_next
            && !self.ui.profile.city.is_empty()
            && self.ui.profile.widgets
            && !self.ui.private()
        {
            self.weather_next = ts + 1800;
            let tx = self.tx.clone();
            let city = self.ui.profile.city.clone();
            let fahrenheit = self.ui.profile.fahrenheit;
            std::thread::spawn(move || {
                let v = weather(&city, fahrenheit);
                let _ = tx.send(Incoming::Weather(city, v));
            });
        }
        if !self.ui.timers.is_empty()
            || self.ui.snap.recording.is_some()
            || self.ui.download.is_some()
        {
            self.dirty[PILL] = true
        }
        let mut changed = false;
        for t in &mut self.ui.timers {
            if t.remaining(ts) == 0 && !t.alerted {
                t.alerted = true;
                changed = true;
            }
        }
        if changed {
            let _ = save("timers.json", &self.ui.timers);
            if !self.ui.quiet {
                self.select(Tab::Live, false);
                unsafe {
                    std::thread::spawn(|| {
                        let _ = windows::Win32::System::Diagnostics::Debug::Beep(880, 120);
                    });
                }
            }
        }
        let fg = unsafe { GetForegroundWindow() };
        if !self.h.contains(&fg) && fg != self.settings.h && fg.0 != 0 {
            self.previous = fg;
            let r = rect(fg);
            let s = self.screen.bounds;
            let title = self
                .ui
                .windows
                .iter()
                .find(|a| a.hwnd == fg)
                .map_or(String::new(), |a| a.exe.clone());
            let full = !title.is_empty()
                && r.left <= s.left
                && r.right >= s.right
                && r.top <= s.top
                && r.bottom >= s.bottom;
            if self.ui.foreground != title || self.full != full {
                self.ui.foreground = title;
                self.full = full;
                self.dirty = [true; 6];
            }
        }
        if ts.is_multiple_of(3) || self.ui.windows.is_empty() {
            let list = apps::windows();
            if !self
                .ui
                .windows
                .iter()
                .map(|a| (&a.title, a.hwnd))
                .eq(list.iter().map(|a| (&a.title, a.hwnd)))
            {
                self.ui.windows = list;
                self.dirty[DOCK] = true;
            }
        }
    }
    fn pointer(&mut self) {
        let p = cursor();
        let r = rect(self.h[PILL]);
        let mut over = inside(r, p);
        if over {
            let radius =
                ((r.bottom - r.top) / 2).min((self.ui.profile.radius as f32 * self.scale) as i32);
            let dx = (radius - (p.x - r.left).min(r.right - p.x)).max(0);
            let dy = (radius - (p.y - r.top).min(r.bottom - p.y)).max(0);
            over = dx * dx + dy * dy <= radius * radius;
        }
        if over && self.ui.focus.is_none() {
            self.held_key = false
        }
        let dock = inside(rect(self.h[DOCK]), p);
        let folded =
            self.ui.active && self.ui.profile.auto_dock && !dock && p.y < self.bar[1].bottom - 6;
        if self.folded_dock != folded {
            self.folded_dock = folded;
            self.dirty[DOCK] = true
        }
        if self.ui.detached
            && self.down.is_none()
            && unsafe { GetAsyncKeyState(1) } < 0
            && !inside(rect(self.h[WING]), p)
            && !inside(rect(self.h[TOP]), p)
        {
            self.close()
        }
        if self.ui.motion.expanded
            && self.ui.countdown.is_none()
            && self.down.is_none()
            && !over
            && unsafe { GetAsyncKeyState(1) } < 0
            && !self.h.contains(&unsafe { WindowFromPoint(p) })
        {
            self.close()
        }
        if self.ui.countdown.is_none() && !self.ui.detached {
            self.ui.motion.pointer(over, self.ui.ms, &self.ui.profile);
        }
        let next = [WING, PILL, DOCK, TOP, WIDGET, BACK]
            .into_iter()
            .filter(|i| self.visible(*i))
            .find_map(|i| self.hit_at(i, p).map(|(n, _)| (i, n)));
        if self.ui.hover != next {
            self.thumbnail = None;
            if let Some((DOCK, n)) = next
                && !self.ui.private()
                && let Some(hit) = self.ui.hits[DOCK].get(n)
                && let Cmd::App(name) = &hit.action
                && let Some(win) = self.ui.windows.iter().find(|win| win.matches(name))
            {
                self.thumbnail = Preview::new(
                    win.hwnd,
                    p.x,
                    rect(self.h[DOCK]).top,
                    self.screen.work,
                    self.scale,
                )
            }
            if let Some((i, _)) = self.ui.hover {
                self.dirty[i] = true
            }
            if let Some((i, _)) = next {
                self.dirty[i] = true
            }
            self.ui.hover = next;
            self.animate(true);
        }
    }
    fn hit_at(&self, i: usize, p: POINT) -> Option<(usize, Hit)> {
        let r = rect(self.h[i]);
        if (i == PILL && self.ui.motion.value > 0. && self.ui.motion.value < 1.)
            || (i == WING && (!self.ui.detached || self.ui.fx.panel.value < 0.94))
            || !inside(r, p)
        {
            return None;
        }
        let s = self.geometry(i).4;
        self.ui.hits[i]
            .iter()
            .enumerate()
            .find(|(_, b)| b.contains((p.x - r.left) as f32 / s, (p.y - r.top) as f32 / s))
            .map(|(idx, b)| (idx, b.clone()))
    }
    fn tick(&mut self, regular: bool) {
        self.ui.ms = self.start.elapsed().as_millis() as u64;
        if regular {
            self.events();
            let ts = now();
            if ts != self.last {
                self.second(ts)
            }
            self.pointer();
            if self.animation {
                return;
            }
        }
        self.ui.motion.held = self.down.is_some()
            || self.ui.input != Input::None
            || self.ui.countdown.is_some()
            || self.held_key;
        let old = self.ui.motion.value;
        let prev = self.ui.profile.reduced;
        self.ui.profile.reduced |= self.system_reduced;
        let moving = self.ui.motion.tick(self.ui.ms, &self.ui.profile);
        self.ui.profile.reduced = prev;
        let fx = self
            .ui
            .advance(prev || self.system_reduced, &mut self.dirty);
        let anim = moving || self.ui.ms.saturating_sub(self.ui.motion.changed) < 160;
        if old != self.ui.motion.value || anim {
            self.dirty[PILL] = true
        }
        self.animate(anim || fx);
    }
    fn settings_event(&mut self, event: Event) {
        match event {
            Event::Nothing => {}
            Event::Restore => self.restore(),
            Event::ResetSafety => {
                let _ = save("failures.json", &0);
                self.ui.safe = false;
                self.dirty[BACK] = true
            }
            Event::Apply(p) => {
                if self.ui.active
                    && (self.ui.profile.monitor != p.monitor
                        || self.ui.profile.coast != p.coast
                        || self.ui.profile.wallpaper != p.wallpaper)
                {
                    self.restore()
                }
                if p.city != self.ui.profile.city || p.fahrenheit != self.ui.profile.fahrenheit {
                    self.ui.weather = None;
                }
                self.ui.profile = *p;
                self.thumbnail = None;
                if self.ui.profile.presentation || !self.ui.profile.media {
                    self.paint.release("art");
                    self.ui.snap.track = None;
                    self.ui.snap.notices.clear()
                }
                self.send(Request::Configure(Box::new(self.ui.profile.clone())));
                self.save();
                self.load();
                if self.layout().is_err() {
                    self.restore()
                }
            }
            Event::Picture(photo) => {
                if let Some(path) = settings::pick(self.settings.h, true) {
                    if self.ui.active && !photo {
                        self.restore()
                    }
                    let tx = self.tx.clone();
                    std::thread::spawn(move || {
                        let target = home().join(if photo { "photo.jpg" } else { "wallpaper.jpg" });
                        let result = (|| -> Option<Pixels> {
                            let img = Pixels::file(&path, if photo { 880 } else { 1920 })?;
                            let raw = std::fs::read(&path).ok()?;
                            let mut jpg = std::io::Cursor::new(Vec::new());
                            image::load_from_memory(&raw)
                                .ok()?
                                .to_rgb8()
                                .write_to(&mut jpg, image::ImageFormat::Jpeg)
                                .ok()?;
                            island::atomic(&target, jpg.get_ref()).ok()?;
                            Some(img)
                        })();
                        let _ = tx.send(match result {
                            Some(img) => Incoming::Imported(
                                photo,
                                if photo { img.rounded(0.13) } else { img },
                            ),
                            None => Incoming::Error("Invalid or oversized picture.".into()),
                        });
                    });
                }
            }
        }
    }
    fn start_timer(&mut self, minutes: u64, title: String) {
        let id = self
            .ui
            .timers
            .iter()
            .map(|t| t.id + 1)
            .max()
            .unwrap_or(0)
            .max(now());
        self.ui.timers.push(Timer {
            id,
            title,
            deadline: now() + minutes * 60,
            duration: minutes * 60,
            paused: None,
            alerted: false,
        });
        self.save_timers();
    }
    fn save_timers(&self) {
        let _ = save("timers.json", &self.ui.timers);
    }
    fn submit(&mut self) {
        let v = self.ui.entry.trim().to_string();
        match self.ui.input {
            Input::Timer => {
                let (minutes, name) = v.split_once(' ').unwrap_or((&v, "Timer"));
                let Ok(min) = minutes.parse::<u64>() else {
                    return;
                };
                if !(1..=10080).contains(&min) {
                    return;
                }
                self.start_timer(min, name.to_string())
            }
            Input::Download => {
                if !v.starts_with("https://") {
                    alert(self.h[PILL], "Use an HTTPS URL with a filename.");
                    return;
                }
                self.ui.download = Some(Download::start(v));
            }
            Input::Folder if valid_name(&v) => {
                self.ui
                    .profile
                    .folders
                    .entry(v)
                    .or_default()
                    .push(self.folder_app.clone());
                self.save()
            }
            _ => return,
        }
        self.ui.input = Input::None;
        self.ui.entry.clear();
    }
    fn launch(&mut self, n: &str, dock: bool) {
        if n == "Windows" {
            self.select(Tab::Apps, true);
            return;
        }
        if dock && let Some(win) = self.ui.windows.iter().find(|a| a.matches(n)) {
            win.switch(self.previous);
            return;
        }
        if let Some(a) = self.ui.apps.iter().find(|a| a.name == n) {
            let path = a.target.clone();
            self.close();
            if !apps::open(&path) {
                alert(
                    self.h[TOP],
                    "Windows could not open this app. Check that it is installed.",
                )
            }
        }
    }
    fn context(&mut self, i: usize, hit: Option<Hit>) {
        let hwnd = self.h[i];
        match hit.map(|v| v.action) {
            Some(Cmd::App(n)) => {
                let pinned = self.ui.profile.pins.contains(&n);
                let mut choices = vec![
                    if pinned { "Unpin" } else { "Pin to dock" }.into(),
                    "Launch".into(),
                    "Choose icon".into(),
                    "Add to folder".into(),
                    "Reset icon".into(),
                ];
                let wins: Vec<_> = self
                    .ui
                    .windows
                    .iter()
                    .filter(|w| w.matches(&n))
                    .cloned()
                    .collect();
                choices.extend(wins.iter().map(|w| {
                    if self.ui.private() {
                        w.exe.clone()
                    } else {
                        w.title.clone()
                    }
                }));
                match popup(hwnd, &choices) {
                    Some(0) => {
                        if pinned {
                            self.ui.profile.pins.retain(|x| x != &n)
                        } else if self.ui.profile.pins.len() < 64 {
                            self.ui.profile.pins.push(n)
                        }
                        self.save()
                    }
                    Some(1) => self.launch(&n, false),
                    Some(2) => {
                        self.ui.pack = Some(n);
                        self.ui.page = 0;
                        self.select(Tab::Apps, true)
                    }
                    Some(3) => {
                        self.folder_app = n;
                        self.select(Tab::Live, true);
                        self.ui.input = Input::Folder;
                        self.ui.entry.clear();
                    }
                    Some(4) => {
                        self.ui.profile.icons.remove(&n);
                        self.save()
                    }
                    Some(v) => wins[v - 5].switch(self.previous),
                    _ => {}
                }
            }
            Some(Cmd::Activity(id)) => {
                if let Some(a) = self.ui.items().into_iter().find(|a| a.id == id) {
                    match popup(
                        hwnd,
                        &[
                            "Prioritize".into(),
                            "Dismiss from compact".into(),
                            "Mute provider".into(),
                            "Show all activities".into(),
                        ],
                    ) {
                        Some(0) => {
                            self.ui.pins.retain(|x| x != &id);
                            self.ui.pins.insert(0, id);
                            let _ = save("priority.json", &self.ui.pins);
                        }
                        Some(1) => self.ui.dismissed.push(id),
                        Some(2) => {
                            self.ui.profile.hidden.push(a.provider);
                            self.save()
                        }
                        Some(3) => {
                            self.ui.dismissed.clear();
                            self.ui.profile.hidden.clear();
                            self.save()
                        }
                        _ => {}
                    }
                }
            }
            _ => self.command(Cmd::Menu, i, 0.),
        }
        self.dirty[PILL] = true
    }
    fn command(&mut self, cmd: Cmd, i: usize, ratio: f32) {
        self.dirty[PILL] = true;
        match cmd {
            Cmd::Dismiss => {
                self.ui.query.clear();
                self.ui.folder.clear();
                self.ui.page = 0;
                self.ui.pack = None;
                self.ui.customize = false;
                self.ui.zoomed = false;
                self.ui.motion.tab = self.ui.profile.initial;
                self.close();
            }
            Cmd::Fold => self.close(),
            Cmd::Zoom => {
                self.ui.zoomed = !self.ui.zoomed;
                self.animate(true);
            }
            Cmd::Appearance => {
                self.select(Tab::Controls, true);
                self.ui.customize = true;
                self.ui.zoomed = false;
                for (state, on) in self
                    .ui
                    .fx
                    .switches
                    .iter_mut()
                    .zip(self.ui.profile.preferences())
                {
                    state.approach(if on { 1. } else { 0. }, 0., 0.04, true);
                }
            }
            Cmd::Mode(mode) => {
                self.ui.profile.theme = mode;
                self.save()
            }
            Cmd::Preference(index) => {
                let p = &mut self.ui.profile;
                match index {
                    0 => p.transparency = !p.transparency,
                    1 => p.magnify = !p.magnify,
                    2 => {
                        p.widgets = !p.widgets;
                        self.weather_next = 0
                    }
                    3 => p.reduced = !p.reduced,
                    _ => return,
                }
                self.animate(true);
                self.tick(false);
                self.save()
            }
            Cmd::City => self.settings.choose_city(&self.ui.profile),
            Cmd::Month(step) => {
                self.ui.month = if step == 0 {
                    0
                } else {
                    (self.ui.month + step).clamp(-1200, 1200)
                };
                self.dirty[WIDGET] = true
            }
            Cmd::Photo => self.settings_event(Event::Picture(true)),
            Cmd::Brightness => self.brightness(Some((ratio * 100.).round() as u32)),
            Cmd::Detached => {
                let open = !self.ui.detached;
                self.close();
                self.ui.detached = open;
                self.dirty[TOP] = true;
                self.dirty[WING] = true;
                if open {
                    self.tick(false);
                    self.brightness(None)
                }
            }
            Cmd::Menu => {
                let items = [
                    "Applications",
                    "Live activities",
                    "Control Center",
                    "Switch window",
                    "Appearance",
                    "Settings",
                    "Restore Windows",
                    "Exit Island",
                ];
                if let Some(v) = popup(self.h[i], &items.map(String::from)) {
                    self.command(
                        [
                            Cmd::Tab(Tab::Apps),
                            Cmd::Tab(Tab::Live),
                            Cmd::Tab(Tab::Controls),
                            Cmd::Switch,
                            Cmd::Appearance,
                            Cmd::Settings,
                            Cmd::Restore,
                            Cmd::Exit,
                        ][v]
                            .clone(),
                        i,
                        0.,
                    )
                }
            }
            Cmd::Settings => self.settings.show(&self.ui.profile),
            Cmd::Activate => self.activate(),
            Cmd::Confirm => {
                self.ui.countdown = None;
                self.close();
                let _ = save("failures.json", &0);
                self.paint.release(self.ui.picture());
            }
            Cmd::Restore => self.restore(),
            Cmd::Exit => self.done = true,
            Cmd::Tab(t) => self.select(t, true),
            Cmd::Preset => {
                self.ui.profile.coast = !self.ui.profile.coast;
                self.ui.profile.widgets = self.ui.profile.coast;
                self.ui.profile.widget_photo = self.ui.profile.coast;
                self.ui.custom = false;
                let _ = save("custom.json", &false);
                self.load();
                self.save()
            }
            Cmd::Open(s) | Cmd::File(s) => {
                self.close();
                if !apps::open(&s) {
                    alert(self.h[TOP], "This Windows page or file is unavailable.")
                }
            }
            Cmd::App(n) => self.launch(&n, i == DOCK),
            Cmd::Switch => {
                let choices: Vec<_> = self
                    .ui
                    .windows
                    .iter()
                    .map(|v| {
                        if self.ui.private() {
                            v.exe.clone()
                        } else {
                            v.title.clone()
                        }
                    })
                    .collect();
                if let Some(n) = popup(self.h[i], &choices) {
                    self.ui.windows[n].switch(self.previous)
                }
            }
            Cmd::Clock => {
                apps::open("ms-settings:dateandtime");
            }
            Cmd::Volume => self.send(Request::Volume((ratio * 100.).round() as u32)),
            Cmd::Mute => self.send(Request::Mute),
            Cmd::Seek => self.send(Request::Seek(ratio)),
            Cmd::Media(v) => self.send(request(v)),
            Cmd::Timer | Cmd::Download => {
                if cmd == Cmd::Download && self.ui.download.as_ref().is_some_and(|d| d.state() < 3)
                {
                    return;
                }
                self.ui.input = if cmd == Cmd::Timer {
                    Input::Timer
                } else {
                    Input::Download
                };
                self.ui.entry.clear();
                foreground(self.h[PILL])
            }
            Cmd::Focus => self.start_timer(25, "Focus".into()),
            Cmd::Toggle(id) => {
                if let Some(t) = self.ui.timers.iter_mut().find(|t| t.id == id) {
                    t.toggle(now());
                    self.save_timers()
                }
            }
            Cmd::Cancel(id) => {
                self.ui.timers.retain(|t| t.id != id);
                self.save_timers()
            }
            Cmd::Record => {
                if self.ui.snap.recording.is_some() {
                    self.send(Request::Save)
                } else if confirm(
                    self.h[PILL],
                    "Allow Island to record your microphone now? Stop & save writes a WAV file to your local IslandDesktop Recordings folder.",
                ) {
                    self.send(Request::Record)
                }
            }
            Cmd::Transfer(cancel) => {
                if let Some(t) = &self.ui.download {
                    if cancel {
                        if t.state() == 3 {
                            self.ui.download = None
                        } else {
                            t.set(2)
                        }
                    } else if t.state() < 2 {
                        t.set(1 - t.state())
                    }
                }
            }
            Cmd::Page(step) => {
                if self.ui.motion.tab == Tab::Live {
                    self.ui.live_page = self.ui.live_page.saturating_add_signed(step as isize)
                } else {
                    self.ui.page = self
                        .ui
                        .page
                        .saturating_add_signed(step as isize)
                        .min(self.ui.pages - 1)
                }
            }
            Cmd::Search => {
                self.select(Tab::Apps, true);
                self.ui.input = Input::Search;
                self.ui.pack = None
            }
            Cmd::Input => foreground(self.h[PILL]),
            Cmd::Submit => self.submit(),
            Cmd::Folders => {
                self.ui.pack = None;
                let mut list = vec!["All applications".to_owned()];
                list.extend(self.ui.profile.folders.keys().cloned());
                if let Some(n) = popup(self.h[i], &list) {
                    self.ui.folder = if n == 0 {
                        String::new()
                    } else {
                        list[n].clone()
                    };
                    self.ui.page = 0
                }
            }
            Cmd::Activity(id) => {
                if let Ok(id) = id.parse::<u64>() {
                    self.command(Cmd::Toggle(id), i, ratio);
                } else if id == "transfer" {
                    apps::open(&home().join("Downloads").to_string_lossy());
                } else if let Some(a) = self.ui.items().into_iter().find(|v| v.id == id)
                    && let Some(Action::Open(name)) = a.actions.first()
                {
                    self.launch(name, false)
                }
            }
            Cmd::Pack(idx) => {
                if let Some(n) = self.ui.pack.take() {
                    self.ui.profile.icons.insert(n, idx as u8);
                    self.save()
                }
            }
        }
    }
    fn key(&mut self, key: u32) {
        self.dirty[PILL] = true;
        if self.ui.countdown.is_some() && !matches!(key, 9 | 13 | 27 | 37..=40) {
            return;
        }
        if key == 117 {
            let labels: Vec<_> = self.ui.hits[PILL].iter().map(|a| a.name.clone()).collect();
            if let Some(i) = popup(self.h[PILL], &labels) {
                self.command(self.ui.hits[PILL][i].action.clone(), PILL, 0.5)
            }
            return;
        }
        if key == 27 {
            if self.ui.countdown.is_some() {
                self.restore()
            } else if self.ui.customize {
                self.select(Tab::Controls, true);
            } else if self.ui.input != Input::None {
                self.ui.input = Input::None;
                self.ui.entry.clear();
                self.ui.query.clear()
            } else if self.ui.pack.take().is_none() {
                self.close()
            }
            return;
        }
        if key == 13 {
            if let Some(hit) = self
                .ui
                .focus
                .and_then(|i| self.ui.hits[PILL].get(i))
                .cloned()
            {
                self.command(hit.action, PILL, 0.5)
            } else if self.ui.motion.tab == Tab::Apps && self.ui.countdown.is_none() {
                if let Some(a) = apps::search(
                    &self.ui.apps,
                    &self.ui.query,
                    &self.ui.profile,
                    &self.ui.folder,
                )
                .first()
                {
                    self.launch(&a.name.clone(), false)
                }
            } else {
                self.submit()
            }
            return;
        }
        if matches!(key, 9 | 37..=40) {
            let len = self.ui.hits[PILL].len();
            if len == 0 {
                return;
            }
            let back = key == 37 || key == 38 || (key == 9 && unsafe { GetKeyState(16) } < 0);
            let index = self.ui.focus.map_or(0, |i| {
                if back {
                    (i + len - 1) % len
                } else {
                    (i + 1) % len
                }
            });
            self.ui.focus = Some(index);
            self.held_key = true;
            let label = &self.ui.hits[PILL][index].name;
            unsafe {
                let _ = SetWindowTextW(self.h[PILL], &HSTRING::from(format!("Island • {label}")));
            }
        }
        if key == 33 || key == 34 {
            self.command(Cmd::Page(if key == 33 { -1 } else { 1 }), PILL, 0.)
        }
    }
    fn character(&mut self, c: char) {
        if c == '\u{16}' {
            if let Some(v) = paste(self.h[PILL]) {
                for ch in v.chars().filter(|c| !c.is_control()) {
                    self.character(ch)
                }
            }
            return;
        }
        if self.ui.motion.tab == Tab::Apps && self.ui.pack.is_none() && !c.is_control() {
            self.ui.input = Input::Search
        }
        if self.ui.input == Input::None {
            return;
        }
        self.ui.focus = None;
        let val = if self.ui.input == Input::Search {
            self.ui.page = 0;
            &mut self.ui.query
        } else {
            &mut self.ui.entry
        };
        if c == '\u{8}' {
            val.pop();
        } else if !c.is_control() && val.len() < 2000 {
            val.push(c)
        }
        self.dirty[PILL] = true
    }
    fn pointer_up(&mut self) {
        let Some((i, hit)) = self.down.take() else {
            return;
        };
        unsafe {
            let _ = ReleaseCapture();
        }
        self.ui.fx.pressed = None;
        self.animate(true);
        if self.ui.fx.scrub.take().is_some() {
            self.animate(true);
            if let Some((
                _,
                Hit {
                    action: Cmd::Tab(t),
                    ..
                },
            )) = self.hit_at(i, cursor())
            {
                self.select(t, true);
            }
            return;
        }
        if let Some((cmd, value)) = self.ui.drag.take() {
            self.animate(true);
            self.dirty[i] = true;
            self.command(cmd, i, value);
            return;
        }
        let p = cursor();
        let Some((_, target)) = self.hit_at(i, p) else {
            return;
        };
        if hit.action == target.action {
            let ratio = (((p.x - rect(self.h[i]).left) as f32 / self.geometry(i).4 - hit.b[0])
                / hit.b[2])
                .clamp(0., 1.);
            self.command(hit.action, i, ratio);
        } else if let (Cmd::App(a), Cmd::App(b)) = (hit.action, target.action) {
            let pins = &mut self.ui.profile.pins;
            if let (Some(from), Some(to)) = (
                pins.iter().position(|n| n == &a),
                pins.iter().position(|n| n == &b),
            ) {
                pins.swap(from, to);
                self.save()
            }
        }
    }
    fn dispatch(&mut self, m: &MSG) -> bool {
        if self.ui.countdown.is_some() && matches!(m.message, settings::COMMAND | RESET) {
            return true;
        }
        if m.message == settings::COMMAND {
            let e = self.settings.command(m.wParam.0, &self.ui.profile);
            self.settings_event(e);
            return true;
        }
        self.ui.ms = self.start.elapsed().as_millis() as u64;
        let Some(i) = self.h.iter().position(|h| *h == m.hwnd) else {
            return false;
        };
        match m.message {
            APPEARANCE if i == TOP => {
                self.ui.windows_dark = windows_dark();
                self.settings.theme(&self.ui.profile);
                self.system_reduced = motion_disabled();
                self.dirty = [true; 6]
            }
            WM_TIMER => self.tick(m.wParam.0 == 1),
            WM_HOTKEY if self.ui.countdown.is_some() && m.wParam.0 != 1 => return true,
            WM_HOTKEY => match m.wParam.0 {
                1 => self.restore(),
                2 => self.select(Tab::Controls, true),
                3 => self.select(Tab::Apps, true),
                _ => self.settings.show(&self.ui.profile),
            },
            WM_LBUTTONDOWN => {
                if self.ui.countdown.is_some() && i != PILL {
                    return true;
                }
                if i != WING && i != TOP && self.ui.detached {
                    self.close()
                }
                if i == PILL && !self.ui.motion.expanded {
                    self.select(self.ui.motion.tab, true);
                    return true;
                }
                if let Some((_, hit)) = self.hit_at(i, cursor()) {
                    if let Cmd::Tab(t) = &hit.action
                        && i == PILL
                        && hit.b[1] < 56.
                        && !self.ui.customize
                    {
                        self.ui.fx.scrub = Some(motion::index(*t));
                        self.animate(true);
                    }
                    self.ui.fx.pressed = Some(i);
                    self.animate(true);
                    self.down = Some((i, hit));
                    unsafe {
                        SetCapture(m.hwnd);
                    }
                }
            }
            WM_MOUSEMOVE => {
                if matches!(i, DOCK | WING | PILL | TOP | WIDGET) && self.down.is_none() {
                    self.pointer();
                }
                if self.ui.fx.scrub.is_some() && i == PILL && self.down.is_some() {
                    let r = rect(self.h[PILL]);
                    let scale = self.geometry(PILL).4;
                    let x = (cursor().x - r.left) as f32 / scale;
                    let mut centers = self.ui.hits[PILL]
                        .iter()
                        .filter(|hit| matches!(hit.action, Cmd::Tab(_)))
                        .map(|hit| hit.b[0] + hit.b[2] * 0.5);
                    if let (Some(first), Some(next)) = (centers.next(), centers.next()) {
                        self.ui.fx.scrub =
                            Some(((x - first) / (next - first).max(1.)).clamp(0., 2.));
                    }
                    self.animate(true);
                }
                if let Some((surface, hit)) = &self.down
                    && matches!(hit.action, Cmd::Volume | Cmd::Brightness | Cmd::Seek)
                {
                    let x = (cursor().x - rect(self.h[*surface]).left) as f32
                        / self.geometry(*surface).4;
                    let value = ((x - hit.b[0]) / hit.b[2]).clamp(0., 1.);
                    self.ui.drag = Some((hit.action.clone(), value));
                    self.dirty[*surface] = true;
                    self.animate(true)
                } else if matches!(i, DOCK | WING)
                    && self.ui.profile.reflections
                    && !self.ui.profile.reduced
                    && !self.system_reduced
                {
                    self.dirty[i] = true
                }
            }
            WM_LBUTTONUP => self.pointer_up(),
            CANCEL_PRESS if self.down.as_ref().is_some_and(|(surface, _)| *surface == i) => {
                self.down = None;
                self.ui.fx.scrub = None;
                self.ui.fx.pressed = None;
                self.ui.drag = None;
                self.animate(true);
                self.dirty[i] = true;
            }
            WM_RBUTTONUP if self.ui.countdown.is_none() => {
                self.context(i, self.hit_at(i, cursor()).map(|(_, h)| h))
            }
            WM_MOUSEWHEEL if i == WIDGET => self.command(
                Cmd::Month(if (m.wParam.0 >> 16) as i16 > 0 { -1 } else { 1 }),
                i,
                0.,
            ),
            WM_MOUSEWHEEL => self.command(
                Cmd::Page(if (m.wParam.0 >> 16) as i16 > 0 { -1 } else { 1 }),
                i,
                0.,
            ),
            WM_KEYDOWN => {
                self.key(m.wParam.0 as u32);
                return false;
            }
            WM_CHAR => {
                if let Some(c) = char::from_u32(m.wParam.0 as u32) {
                    self.character(c)
                }
            }
            QUIT | RESTORE => self.done = true,
            RESET => self.settings.show(&self.ui.profile),
            LOCK => {
                self.ui.locked =
                    matches!(m.wParam.0 as u32, WTS_SESSION_LOCK | WTS_REMOTE_DISCONNECT);
                if self.ui.locked {
                    self.thumbnail = None;
                    self.ui.weather = None;
                    self.weather_next = 0;
                    self.ui.snap.track = None;
                    self.ui.snap.notices.clear();
                    self.ui.entry.clear();
                    self.ui.query.clear();
                    self.paint.release("art");
                    self.close()
                }
                let mut p = self.ui.profile.clone();
                p.presentation |= self.ui.locked;
                self.send(Request::Configure(Box::new(p)));
                self.dirty = [true; 6]
            }
            SCREEN | RESTART if i == TOP => {
                if self.ui.active {
                    self.restore()
                } else {
                    let _ = self.layout();
                }
            }
            REPOSITION if self.ui.active => {
                let work = display(self.ui.profile.monitor).work;
                if work != self.screen.work && self.layout().is_err() {
                    self.restore()
                }
            }
            _ => return false,
        }
        true
    }
    fn run(&mut self) -> Result<()> {
        unsafe {
            let mut m = MSG::default();
            while !self.done {
                if self.animation {
                    if self.clock.due(self.ui.profile.fps) {
                        self.tick(false);
                        self.draw()?;
                    }
                    if !PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                        continue;
                    }
                    if m.message == WM_QUIT {
                        break;
                    }
                } else if GetMessageW(&mut m, None, 0, 0).0 <= 0 {
                    break;
                }
                if !self.dispatch(&m) && !IsDialogMessageW(self.settings.h, &m).as_bool() {
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                if !self.done {
                    self.draw()?;
                }
            }
            Ok(())
        }
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        if let Some(d) = &self.ui.download {
            d.set(2)
        }
        let _ = self.shell.restore();
        self.service.finish();
        destroy(&self.h);
    }
}
fn run() -> Result<()> {
    let existing = primary();
    if existing.0 != 0 {
        unsafe { PostMessageW(existing, RESET, WPARAM(0), LPARAM(0))? }
        return Ok(());
    }
    if home().join("recovery.json").exists() {
        mark_failure();
        recover()?
    }
    let mut desktop = Desktop::new()?;
    desktop.run()
}
fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if let Err(e) = run() {
            mark_failure();
            alert(
                HWND(0),
                &format!(
                    "Island could not continue. Run restore.exe if recovery is incomplete.\n{e}"
                ),
            )
        }
        CoUninitialize();
    }
}
