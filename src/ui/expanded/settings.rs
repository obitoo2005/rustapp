use super::*;

impl Scene<'_> {
    pub(super) fn personalize(&mut self) {
        let ink = self.ink();
        self.title([122., 16., 348., 46.], "Appearance", 31., true);
        for (i, (mode, label)) in [
            (Theme::Light, "Light"),
            (Theme::Dark, "Dark"),
            (Theme::System, "Auto"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 36. + 182. * i as f32;
            self.hit([x - 5., 80., 172., 156.], Cmd::Mode(mode), label);
            let b = [x, 88., 162., 114.];
            if !self.p.image("$thumb", b) {
                self.p.fill(b, 18., 0x94bdea, 1.);
            }
            let mini = [x + 41., 123., 80., 53.];
            self.p.fill([x + 40., 127., 82., 53.], 9., 0, 0.20);
            for dark in [false, true] {
                if mode == Theme::System {
                    let l = x + if dark { 81. } else { 0. };
                    self.p.clip([l, 88., 81., 114.]);
                } else if dark != (mode == Theme::Dark) {
                    continue;
                }
                self.p.fill(
                    b,
                    18.,
                    if dark { 0x001647 } else { 0xffe1db },
                    if dark { 0.52 } else { 0.13 },
                );
                self.p
                    .fill(mini, 8., if dark { 0x232837 } else { 0xf8f8fe }, 0.83);
                for (j, c) in [0xff5144, 0xffbd1a, 0x23c944].into_iter().enumerate() {
                    self.p
                        .fill([x + 47. + j as f32 * 11., 128., 6., 6.], 3., c, 1.);
                }
                for (j, w) in [60., 39.].into_iter().enumerate() {
                    self.p.fill(
                        [x + 49., 145. + j as f32 * 14., w, 7.],
                        3.5,
                        if dark { WHITE } else { 0x545472 },
                        0.15,
                    );
                }
                if mode == Theme::System {
                    self.p.unclip();
                }
            }
            self.p.rim(b, 18., WHITE, 0.67, 1.);
            if mode == self.ui.profile.theme {
                self.p.rim(
                    [x - 4., 83., 170., 123.],
                    21.,
                    if self.p.contrast { WHITE } else { 0x007aff },
                    1.,
                    4.,
                );
            }
            self.p
                .typeface([x, 206., 162., 30.], label, 18., ink, true, 500);
        }
        self.card([20., 254., 552., 245.], 21.);
        for (i, (label, on)) in [
            "Liquid Glass",
            "Dock magnification",
            "Desktop widgets",
            "Reduce motion",
        ]
        .into_iter()
        .zip(self.ui.profile.preferences())
        .enumerate()
        {
            let y = 258. + 59.5 * i as f32;
            let hot = self.hit(
                [29., y, 534., 59.],
                Cmd::Preference(i),
                &format!("{label} {}", if on { "on" } else { "off" }),
            );
            if i > 0 {
                self.p.fill([43., y, 512., 1.], 0., ink, 0.14);
            }
            let icon = [44., y + 9., 45., 41.];
            self.p
                .fill(icon, 11., [0x1687ff, 0x8747e5, 0x16a26a, 0x007aff][i], 1.);
            self.p.fill([44., y + 9., 45., 21.], 10., WHITE, 0.15);
            self.p.rim(icon, 11., WHITE, 0.43, 1.);
            self.p.symbol(icon, 25 + i as i32, WHITE);
            self.p
                .typeface([111., y, 372., 59.], label, 20., ink, false, 500);
            let state = self.ui.fx.switches[i];
            let rail = [498., y + 15.5, 55., 28.];
            if on || self.p.dark {
                self.p.component(
                    rail,
                    if on {
                        Component::SwitchOn
                    } else {
                        Component::SwitchOff
                    },
                    self.p.dark,
                );
            } else {
                self.p.fill(rail, 14., 0x242432, 0.25);
            }
            let lift = if self.ui.fx.instant {
                0.
            } else {
                (state.velocity.abs() * 72. + if hot { 0.18 } else { 0. }).min(1.)
            };
            let center = 512. + 27. * state.value;
            self.p
                .fill([center - 12.5, y + 18.5, 25., 25.], 12.5, 0, 0.13);
            self.p
                .fill([center - 12., y + 17.5, 24., 24.], 12., WHITE, 1.);
            if self.ui.profile.transparency && lift > 0. {
                self.p.lens(
                    [center - 15. - lift * 5., y + 13., 30. + lift * 10., 32.],
                    lift,
                    1.,
                    16.,
                );
            }
        }
        self.button(
            [25., 533., 161., 44.],
            Cmd::Settings,
            "All Settings…",
            false,
        );
        self.button(
            [472., 535., 96., 42.],
            Cmd::Tab(Tab::Controls),
            "Done",
            true,
        );
    }

    pub(super) fn controls(&mut self) {
        let ink = self.ink();
        let soft = self.secondary();
        let s = self.ui.snap.clone();
        self.card([18., 76., 232., 200.], 21.);
        for (i, (label, detail, uri)) in [
            ("Wi-Fi", s.wifi.as_str(), "ms-settings:network-wifi"),
            ("Bluetooth", s.bluetooth.as_str(), "ms-settings:bluetooth"),
            ("Airplane Mode", "", "ms-settings:network-airplanemode"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 84. + 61. * i as f32;
            self.hit([24., y, 220., 60.], open(uri), &format!("{label} settings"));
            let icon = [38., y + 6., 49., 49.];
            self.p.component(
                icon,
                if detail == "On" {
                    Component::Radio
                } else {
                    Component::Inactive
                },
                self.p.dark,
            );
            self.p.symbol(icon, i as i32, WHITE);
            self.p
                .typeface([104., y + 4., 141., 26.], label, 18.5, ink, false, 600);
            self.p.typeface(
                [105., y + 28., 138., 23.],
                if detail.is_empty() {
                    "Settings"
                } else {
                    detail
                },
                16.,
                soft,
                false,
                400,
            );
        }
        let focus = [264., 76., 212., 87.];
        self.card(focus, 21.);
        self.hit(focus, open("ms-settings:quiethours"), "Focus settings");
        self.p
            .component([280., 94., 51., 51.], Component::Moon, self.p.dark);
        self.p.symbol([280., 94., 51., 51.], 3, WHITE);
        self.p.text([345., 96., 94., 44.], "Focus", 19., ink, false);
        self.p
            .text([441., 96., 25., 44.], "\u{e76c}", 15., ink, true);
        let mirror = [264., 178., 212., 98.];
        self.card(mirror, 21.);
        self.hit(
            mirror,
            open("ms-settings:display"),
            "Screen mirroring settings",
        );
        self.p.symbol([269., 182., 75., 88.], 5, ink);
        self.p
            .text([346., 198., 123., 25.], "Screen", 19., ink, false);
        self.p
            .text([346., 221., 123., 25.], "Mirroring", 19., ink, false);
        for (i, (name, cmd, level, uri)) in [
            (
                "Display",
                Cmd::Brightness,
                self.ui.brightness,
                "ms-settings:display",
            ),
            ("Sound", Cmd::Volume, s.volume, "ms-settings:sound"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 291. + 93. * i as f32;
            self.card([18., y, 458., 82.], 19.);
            self.hit(
                [32., y + 1., 430., 31.],
                open(uri),
                &format!("{name} settings"),
            );
            self.p.text([38., y + 3., 388., 30.], name, 20., ink, false);
            let icon = [35., y + 33., 44., 42.];
            if i == 0 {
                self.p.symbol(icon, 6, ink);
            } else {
                self.p.text(
                    icon,
                    if s.muted { "\u{e74f}" } else { "\u{e767}" },
                    23.,
                    ink,
                    true,
                );
            }
            if let Some(level) = level {
                self.hit(
                    icon,
                    if i == 0 { open(uri) } else { Cmd::Mute },
                    if i == 0 {
                        "Display settings"
                    } else {
                        "Mute or unmute"
                    },
                );
                let value = self
                    .ui
                    .drag
                    .as_ref()
                    .filter(|(c, _)| c == &cmd)
                    .map_or(level as f32 / 100., |(_, v)| *v);
                self.slider(
                    [86., y + 33., if i == 0 { 372. } else { 318. }, 42.],
                    value,
                    cmd,
                    name,
                );
                if i == 1 {
                    self.p.typeface(
                        [410., y + 32., 62., 43.],
                        &format!("{:.0}%", 100. * value),
                        18.,
                        soft,
                        true,
                        500,
                    );
                }
            } else {
                self.button(
                    [86., y + 33., 372., 39.],
                    open(uri),
                    "Open Windows settings",
                    false,
                );
            }
        }
        for (i, (label, symbol, cmd)) in [
            ("Keyboard", 4, open("ms-settings:easeofaccess-keyboard")),
            ("Battery", 18, open("ms-settings:powersleep")),
            ("Output", 17, open("ms-settings:sound")),
            ("Customize", 19, Cmd::Appearance),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 75. + 114. * i as f32;
            self.hit([x - 54., 478., 108., 105.], cmd, label);
            let b = [x - 33., 482., 66., 66.];
            self.card(b, 33.);
            self.p.symbol(
                if symbol == 4 {
                    [x - 37., 478., 74., 74.]
                } else {
                    [x - 28., 487., 56., 56.]
                },
                symbol,
                ink,
            );
            self.p
                .typeface([x - 56., 551., 112., 27.], label, 17., ink, true, 500);
        }
    }
}
