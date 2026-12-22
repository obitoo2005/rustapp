use super::*;
mod live;
mod settings;

impl Scene<'_> {
    pub(super) fn ink(&self) -> u32 {
        if self.p.dark { WHITE } else { 0x0b0b0e }
    }
    fn secondary(&self) -> u32 {
        if self.p.dark { 0xd5d9e1 } else { 0x444452 }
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
                0.108
            } else {
                0.35
            },
        );
        self.p.rim(b, r, WHITE, if dark { 0.26 } else { 0.72 }, 1.2);
    }
    fn title(&mut self, b: Box4, s: &str, n: f32, center: bool) {
        self.p.typeface(b, s, n, self.ink(), center, 700)
    }
    pub(super) fn expanded(&mut self) {
        let (actual_w, actual_h) = (self.w, self.h);
        let (tw, th) = self.ui.target_size();
        let tab = self.ui.motion.tab;
        let appearance = self.ui.customize && tab == Tab::Controls;
        let v = self.p.view;
        // Keep the grid stable throughout a spring transition. Reflow at the
        // display boundary, independent of the width of an intermediate frame.
        let (w, h) = if tab == Tab::Apps {
            if v.scale > 0. {
                (
                    tw.min(v.screen[0] as f32 / v.scale - 12.).max(400.),
                    th.min((v.screen[1] - v.origin[1]) as f32 / v.scale - 3.)
                        .max(590.),
                )
            } else {
                (tw.min(actual_w.max(440.)), th.min(actual_h.max(590.)))
            }
        } else if appearance {
            (592., 610.)
        } else {
            (tw, th)
        };
        let (sx, sy) = (actual_w / w, actual_h / h);
        self.w = w;
        self.h = h;
        self.p.transform(sx, sy, 0., 0.);
        let radius = (self.ui.profile.radius as f32 * if tab == Tab::Apps { 0.68 } else { 0.56 })
            .min(h * 0.5);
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
                if dark { 0x081125 } else { 0xfffafd },
                if v.over_desktop { 0.46 } else { 0.72 },
            );
        } else {
            self.p.fill(
                b,
                radius,
                if self.p.contrast {
                    0
                } else if dark {
                    0x182236
                } else {
                    0xe3e7ee
                },
                1.,
            );
        }
        self.p.rim(
            [0.9, 0.9, w - 1.8, h - 1.8],
            radius - 0.9,
            WHITE,
            if dark { 0.36 } else { 0.84 },
            1.6,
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
                    self.title(
                        [28., 13., w - 244., 48.],
                        if live { "Live" } else { "Control Center" },
                        if live { 34. } else { 31. },
                        false,
                    );
                    let alpha = self.p.alpha;
                    if !(self.ui.focus.is_some()
                        || matches!(self.ui.hover, Some((PILL, _)))
                        || self.ui.fx.scrub.is_some()
                        || self.p.contrast)
                    {
                        self.p.alpha = 0.;
                    }
                    self.tabs(w - 211., 16., 43., false);
                    self.p.alpha = alpha;
                    let b = [w - 62., 17., 41., 41.];
                    self.card(b, 21.);
                    if live {
                        self.hit(b, Cmd::Menu, "Island menu");
                        for i in 0..3 {
                            self.p
                                .fill([w - 52. + i as f32 * 8., 35., 4., 4.], 2., self.ink(), 1.);
                        }
                    } else {
                        self.hit(b, Cmd::Appearance, "Appearance");
                        self.p.symbol(b, 15, self.ink());
                    }
                    if live { self.live() } else { self.controls() }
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
            (0xff524e, Cmd::Dismiss, "Close view"),
            (0xffbd21, Cmd::Fold, "Minimize"),
            (0x21c543, Cmd::Zoom, "Toggle zoom"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 38. + 29. * i as f32;
            let hot = self.hit([x - 13., 24., 26., 27.], cmd, name);
            self.p.fill([x - 10., 28., 20., 20.], 10., color, 1.);
            self.p.rim([x - 10., 28., 20., 20.], 10., WHITE, 0.33, 1.);
            if hot || self.p.contrast {
                self.p.text(
                    [x - 10., 28., 20., 20.],
                    ["\u{e711}", "\u{e738}", "\u{e740}"][i],
                    11.,
                    0x332624,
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
        let stretch = (fx.tab.velocity.abs() * 1600.).min(22.);
        let track = [x, y, 3. * pitch + 6., 44.];
        self.p.fill([x, y + 4., track[2], 44.], 22., 0, 0.09);
        self.card(track, 22.);
        let b = [
            x + 3. + value * pitch - stretch * 0.5,
            y + 3.,
            pitch + stretch,
            38.,
        ];
        self.card(b, 19.);
        if self.p.alpha > 0. && self.ui.profile.transparency && !fx.instant {
            self.p.lens(b, 1., lift, 19.);
        }
        for (i, (name, tab)) in [
            ("Live", Tab::Live),
            ("Controls", Tab::Controls),
            ("Apps", Tab::Apps),
        ]
        .into_iter()
        .enumerate()
        {
            let l = x + 3. + pitch * i as f32;
            self.hit([l, y, pitch, 44.], Cmd::Tab(tab), name);
            let ink = if self.ui.motion.tab == tab {
                0xffae00
            } else {
                self.ink()
            };
            let left = if labels {
                l + if i == 1 { 2. } else { 9. }
            } else {
                l + (pitch - 38.) * 0.5
            };
            self.p.symbol([left, y + 3., 38., 38.], 14 + i as i32, ink);
            if labels {
                self.p.typeface(
                    [left + 37., y, pitch - 38., 44.],
                    name,
                    16.,
                    self.ink(),
                    false,
                    600,
                );
            }
        }
    }
    fn apps(&mut self) {
        let (w, h) = (self.w, self.h);
        let pack = self.ui.pack.is_some();
        let narrow = w < 650.;
        let labels = w >= 856.;
        self.title([132., 14., 102., 46.], "Apps", 26., false);
        let pitch = if labels { 111. } else { 44. };
        self.tabs(
            if narrow {
                w - 162.
            } else if labels {
                (w - 340.) * 0.5 - 27.
            } else {
                238.
            },
            16.,
            pitch,
            labels,
        );
        let y = if narrow { 70. } else { 16. };
        let field = if narrow {
            w - 110.
        } else {
            (w - 482.).clamp(166., 200.)
        };
        let folder = [w - field - 86., y, 48., 44.];
        self.card(folder, 22.);
        self.hit(folder, Cmd::Folders, "Folders");
        self.p.symbol(folder, 30, self.ink());
        let search = [w - 22. - field, y, field, 44.];
        self.card(search, 22.);
        if !pack {
            self.hit(search, Cmd::Search, "Search installed apps");
        }
        let focused = self.ui.input == Input::Search && !pack;
        if focused {
            self.p.rim(search, 22., BLUE, 0.9, 2.);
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
            .symbol([search[0] + 3., y + 3., 38., 38.], 31, self.secondary());
        self.p.text(
            [search[0] + 44., y, field - 55., 44.],
            text,
            16.,
            if self.ui.query.is_empty() {
                self.secondary()
            } else {
                self.ink()
            },
            false,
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
        let top = y + 66.;
        let cols = self
            .ui
            .profile
            .columns
            .min(((w - 48.) / 94.).floor() as usize)
            .max(1);
        let rows = (((h - top - 14.) / 96.).floor() as usize).clamp(1, 6);
        let count = cols * rows;
        self.ui.pages = list.len().div_ceil(count).max(1);
        self.ui.page = self.ui.page.min(self.ui.pages - 1);
        let dx = (w - 48.) / cols as f32;
        let dy = (h - top - if self.ui.pages > 1 { 39. } else { 18. }) / rows as f32;
        for (i, a) in list
            .iter()
            .skip(self.ui.page * count)
            .take(count)
            .enumerate()
        {
            let x = 24. + (i % cols) as f32 * dx;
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
            let n = 64f32.min(dy - 29.);
            let l = x + (dx - n) * 0.5;
            let t = y + 4.;
            if !matches!(a.icon, Some(43 | 47)) {
                for (d, opacity) in [(5., 0.06), (3., 0.10), (1., 0.11)] {
                    self.p
                        .fill([l - d * 0.5, t + 4., n + d, n], n * 0.29, 0x101426, opacity);
                }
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
            self.p.typeface(
                [x, y + n + 7., dx, 22.],
                &label,
                if label.chars().count() > 10 {
                    14.
                } else {
                    15.5
                },
                self.ink(),
                true,
                600,
            );
        }
        if list.is_empty() {
            self.p.text(
                [0., top + 32., w, 44.],
                "No matching apps",
                18.,
                self.secondary(),
                true,
            );
        }
        if self.ui.pages > 1 {
            self.glyph(
                [w / 2. - 90., h - 38., 42., 32.],
                Cmd::Page(-1),
                "\u{e76b}",
                "Previous page",
            );
            self.glyph(
                [w / 2. + 48., h - 38., 42., 32.],
                Cmd::Page(1),
                "\u{e76c}",
                "Next page",
            );
            self.p.text(
                [w / 2. - 48., h - 38., 96., 32.],
                &format!("{} / {}", self.ui.page + 1, self.ui.pages),
                14.,
                self.secondary(),
                true,
            );
        }
    }
}
