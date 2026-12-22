use super::*;
mod live;
mod settings;

impl Scene<'_> {
    pub(super) fn ink(&self) -> u32 {
        if self.p.dark { WHITE } else { 0x111218 }
    }
    fn secondary(&self) -> u32 {
        if self.p.dark { 0xb9beca } else { 0x525766 }
    }
    fn card(&self, b: Box4, r: f32) {
        let dark = self.p.dark;
        self.p.fill(
            b,
            r,
            WHITE,
            if self.p.contrast {
                0.
            } else if dark {
                0.058
            } else {
                0.38
            },
        );
        self.p.rim(
            [b[0] + 0.375, b[1] + 0.375, b[2] - 0.75, b[3] - 0.75],
            (r - 0.375).max(0.),
            WHITE,
            if self.p.contrast {
                0.9
            } else if dark {
                0.095
            } else {
                0.30
            },
            0.7,
        );
    }
    fn title(&mut self, b: Box4, s: &str, n: f32, center: bool) {
        self.p.typeface(b, s, n, self.ink(), center, 600)
    }
    pub(super) fn expanded(&mut self) {
        let (actual_w, actual_h) = (self.w, self.h);
        let (tw, th) = self.ui.target_size();
        let tab = self.ui.motion.tab;
        let appearance = self.ui.customize && tab == Tab::Controls;
        let v = self.p.view;
        let (w, h) = if tab == Tab::Apps {
            if v.scale > 0. {
                (
                    tw.min(v.screen[0] as f32 / v.scale - 12.).max(380.),
                    th.min((v.screen[1] - v.origin[1]) as f32 / v.scale - 4.)
                        .max(430.),
                )
            } else {
                (tw.min(actual_w.max(400.)), th.min(actual_h.max(430.)))
            }
        } else if appearance {
            (464., 456.)
        } else {
            (tw, th)
        };
        let (sx, sy) = (actual_w / w, actual_h / h);
        self.w = w;
        self.h = h;
        self.p.transform(sx, sy, 0., 0.);
        let radius = (if tab == Tab::Apps { 24f32 } else { 22f32 }).min(h * 0.5);
        let b = [0., 0., w, h];
        let dark = self.p.dark;
        if self.ui.profile.transparency && !self.p.contrast && v.scale > 0. {
            let center = v.screen[0] / 2 + (self.ui.profile.offset as f32 * v.scale) as i32;
            let pw = (w * v.scale).round() as i32;
            self.p.view.origin[0] = (center - pw / 2).clamp(0, (v.screen[0] - pw).max(0));
            self.p.sheet(b, radius);
            self.p.view = v;
            self.p.fill(
                b,
                radius,
                if dark { 0x0c1018 } else { 0xf9fafd },
                if v.over_desktop {
                    if dark { 0.54 } else { 0.34 }
                } else if dark {
                    0.78
                } else {
                    0.76
                },
            );
        } else {
            self.p.fill(
                b,
                radius,
                if self.p.contrast {
                    0
                } else if dark {
                    0x161a24
                } else {
                    0xe8ebf2
                },
                1.,
            );
        }
        self.p.rim(
            [0.45, 0.45, w - 0.9, h - 0.9],
            radius - 0.45,
            WHITE,
            if self.p.contrast {
                0.95
            } else if dark {
                0.14
            } else {
                0.48
            },
            0.75,
        );
        if appearance {
            self.traffic();
            self.personalize();
        } else {
            match tab {
                Tab::Apps => {
                    self.traffic();
                    self.apps();
                }
                Tab::Controls | Tab::Live => {
                    let live = tab == Tab::Live;
                    let pitch = 76.;
                    let track_w = 3. * pitch + 4.;
                    self.tabs((w - track_w) * 0.5 - 10., 12., pitch, true);
                    let btn = [w - 44., 12., 28., 28.];
                    self.card(btn, 14.);
                    if live {
                        self.hit(btn, Cmd::Menu, "Island menu");
                        self.p.symbol(btn, 32, self.ink());
                        self.live();
                    } else {
                        self.hit(btn, Cmd::Appearance, "Appearance");
                        self.p.symbol(btn, 19, self.ink());
                        self.controls();
                    }
                }
            }
        }
        self.p.transform(1., 1., 0., 0.);
        for hit in &mut self.ui.hits[PILL] {
            let [x, y, a, b] = hit.b;
            hit.b = [x * sx, y * sy, a * sx, b * sy];
        }
    }
    fn traffic(&mut self) {
        for (i, (color, cmd, name)) in [
            (0xff5f57, Cmd::Dismiss, "Close view"),
            (0xfebc2e, Cmd::Fold, "Minimize"),
            (0x28c840, Cmd::Zoom, "Toggle zoom"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 24. + 21. * i as f32;
            let hot = self.hit([x - 10., 16., 20., 20.], cmd, name);
            self.p.fill([x - 6., 20., 12., 12.], 6., color, 1.);
            self.p.rim([x - 6., 20., 12., 12.], 6., 0, 0.14, 0.6);
            if hot || self.p.contrast {
                self.p.text(
                    [x - 6., 20., 12., 12.],
                    ["\u{e711}", "\u{e738}", "\u{e740}"][i],
                    7.,
                    0x2b1d1c,
                    true,
                );
            }
        }
    }
    fn tabs(&mut self, x: f32, y: f32, pitch: f32, labels: bool) {
        let fx = &self.ui.fx;
        let value = if fx.width.value == 0. {
            crate::motion::index(self.ui.motion.tab)
        } else {
            fx.tab.value
        };
        let lift = (fx.press.value + fx.tab.velocity.abs() * 96.).min(1.);
        let stretch = (fx.tab.velocity.abs() * 1200.).min(16.);
        let h = 28.;
        let track = [x, y, 3. * pitch + 4., h];
        self.p.fill(
            track,
            h * 0.5,
            if self.p.dark { WHITE } else { 0x161a26 },
            if self.p.dark { 0.065 } else { 0.055 },
        );
        self.p.rim(
            [track[0] + 0.35, track[1] + 0.35, track[2] - 0.7, h - 0.7],
            h * 0.5 - 0.35,
            WHITE,
            if self.p.dark { 0.09 } else { 0.25 },
            0.65,
        );
        let b = [
            x + 2. + value * pitch - stretch * 0.5,
            y + 2.,
            pitch + stretch,
            h - 4.,
        ];
        self.p.fill(
            [b[0], b[1] + 0.9, b[2], b[3]],
            (h - 4.) * 0.5,
            0,
            if self.p.dark { 0.20 } else { 0.06 },
        );
        self.p.fill(
            b,
            (h - 4.) * 0.5,
            WHITE,
            if self.p.dark { 0.14 } else { 0.86 },
        );
        self.p.rim(
            [b[0] + 0.3, b[1] + 0.3, b[2] - 0.6, b[3] - 0.6],
            (h - 4.) * 0.5 - 0.3,
            WHITE,
            if self.p.dark { 0.16 } else { 0.55 },
            0.6,
        );
        if self.p.alpha > 0. && self.ui.profile.transparency && !fx.instant && lift > 0.05 {
            self.p.lens(b, lift * 0.65, lift, (h - 4.) * 0.5);
        }
        for (i, (name, tab)) in [
            ("Live", Tab::Live),
            ("Controls", Tab::Controls),
            ("Apps", Tab::Apps),
        ]
        .into_iter()
        .enumerate()
        {
            let l = x + 2. + pitch * i as f32;
            self.hit([l, y, pitch, h], Cmd::Tab(tab), name);
            let active = self.ui.motion.tab == tab;
            let ink = if active { self.ink() } else { self.secondary() };
            let icon_color = if active {
                if self.p.dark { 0xffb340 } else { 0xe08200 }
            } else {
                self.secondary()
            };
            if labels {
                let icon_x = l + match i {
                    0 => 14.,
                    1 => 7.,
                    _ => 12.,
                };
                self.p
                    .symbol([icon_x, y + 4., 18., 20.], 14 + i as i32, icon_color);
                self.p.typeface(
                    [icon_x + 19., y, pitch - (icon_x - l) - 20., h],
                    name,
                    11.5,
                    ink,
                    false,
                    if active { 600 } else { 500 },
                );
            } else {
                self.p.symbol(
                    [l + (pitch - 22.) * 0.5, y + 3., 22., 22.],
                    14 + i as i32,
                    icon_color,
                );
            }
        }
    }
    fn apps(&mut self) {
        let (w, h) = (self.w, self.h);
        let pack = self.ui.pack.is_some();
        let narrow = w < 540.;
        let labels = w >= 660.;
        self.title([82., 12., 66., 28.], "Apps", 17., false);
        let pitch = if labels { 78. } else { 34. };
        let track_w = 3. * pitch + 4.;
        self.tabs(
            if narrow {
                w - track_w - 16.
            } else if labels {
                (w - track_w) * 0.5 - 12.
            } else {
                162.
            },
            12.,
            pitch,
            labels,
        );
        let y = if narrow { 50. } else { 12. };
        let field = if narrow {
            w - 68.
        } else {
            (w - 498.).clamp(124., 176.)
        };
        let search = [w - 16. - field, y, field, 28.];
        let folder = [search[0] - 36., y, 30., 28.];
        self.card(folder, 14.);
        self.hit(folder, Cmd::Folders, "Folders");
        self.p.symbol(folder, 30, self.ink());
        self.card(search, 14.);
        if !pack {
            self.hit(search, Cmd::Search, "Search installed apps");
        }
        let focused = self.ui.input == Input::Search && !pack;
        if focused {
            self.p.rim(search, 14., BLUE, 0.9, 1.5);
        }
        let text = if pack {
            "Choose icon"
        } else if !self.ui.query.is_empty() {
            &self.ui.query
        } else if !self.ui.folder.is_empty() {
            &self.ui.folder
        } else {
            "Search"
        };
        self.p
            .symbol([search[0] + 4., y + 3., 22., 22.], 31, self.secondary());
        self.p.typeface(
            [search[0] + 27., y, field - 36., 28.],
            text,
            12.,
            if self.ui.query.is_empty() {
                self.secondary()
            } else {
                self.ink()
            },
            false,
            400,
        );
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
        let top = y + 44.;
        let cols = self
            .ui
            .profile
            .columns
            .min(((w - 36.) / 88.).floor() as usize)
            .max(1);
        let rows = (((h - top - 14.) / 74.).floor() as usize).clamp(1, 6);
        let count = cols * rows;
        self.ui.pages = list.len().div_ceil(count).max(1);
        self.ui.page = self.ui.page.min(self.ui.pages - 1);
        let dx = (w - 36.) / cols as f32;
        let dy = (h - top - if self.ui.pages > 1 { 34. } else { 14. }) / rows as f32;
        for (i, a) in list
            .iter()
            .skip(self.ui.page * count)
            .take(count)
            .enumerate()
        {
            let x = 18. + (i % cols) as f32 * dx;
            let y = top + (i / cols) as f32 * dy;
            self.hit(
                [x + 1., y, dx - 2., dy - 2.],
                if pack {
                    Cmd::Pack(a.icon.unwrap())
                } else {
                    Cmd::App(a.name.clone())
                },
                &a.name,
            );
            let n = 44f32.min(dy - 24.);
            let l = x + (dx - n) * 0.5;
            let t = y + 4.;
            if !matches!(a.icon, Some(43 | 47)) {
                self.p.fill(
                    [l + 1., t + 2., n - 2., n - 1.],
                    n * 0.24,
                    0x0a0d16,
                    if self.p.dark { 0.18 } else { 0.10 },
                );
            }
            if pack {
                self.p
                    .image(&format!("{:02}", a.icon.unwrap()), [l, t, n, n]);
            } else {
                self.icon(a, l, t, n);
            }
            let label = if a.name.chars().count() > 14 {
                format!("{}…", a.name.chars().take(12).collect::<String>())
            } else {
                a.name.clone()
            };
            self.p
                .typeface([x, y + n + 6., dx, 18.], &label, 11., self.ink(), true, 500);
        }
        if list.is_empty() {
            self.p.text(
                [0., top + 24., w, 34.],
                "No matching apps",
                14.,
                self.secondary(),
                true,
            );
        }
        if self.ui.pages > 1 {
            self.glyph(
                [w / 2. - 70., h - 32., 32., 24.],
                Cmd::Page(-1),
                "\u{e76b}",
                "Previous page",
            );
            self.glyph(
                [w / 2. + 38., h - 32., 32., 24.],
                Cmd::Page(1),
                "\u{e76c}",
                "Next page",
            );
            self.p.text(
                [w / 2. - 38., h - 32., 76., 24.],
                &format!("{} / {}", self.ui.page + 1, self.ui.pages),
                11.5,
                self.secondary(),
                true,
            );
        }
    }
}
