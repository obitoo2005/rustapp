use super::*;

impl Scene<'_> {
    pub(super) fn personalize(&mut self) {
        let ink = self.ink();
        let soft = self.secondary();
        self.title([110., 12., 244., 28.], "Appearance", 17., true);
        for (i, (mode, label)) in [
            (Theme::Light, "Light"),
            (Theme::Dark, "Dark"),
            (Theme::System, "Auto"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 16. + 150. * i as f32;
            self.hit([x - 4., 52., 140., 118.], Cmd::Mode(mode), label);
            let b = [x, 58., 132., 86.];
            if !self.p.image_rounded("$thumb", b, 12.) {
                self.p.fill(b, 12., 0x94bdea, 1.);
            }
            let mini = [x + 28., 78., 76., 46.];
            for dark in [false, true] {
                if mode == Theme::System {
                    let l = x + if dark { 66. } else { 0. };
                    self.p.clip([l, 58., 66., 86.]);
                } else if dark != (mode == Theme::Dark) {
                    continue;
                }
                self.p.fill(
                    b,
                    12.,
                    if dark { 0x050b18 } else { 0xffffff },
                    if dark { 0.42 } else { 0.08 },
                );
                // Subtle realistic mini window preview.
                self.p
                    .fill([mini[0], mini[1] + 2., mini[2], mini[3]], 7., 0, 0.18);
                self.p
                    .fill(mini, 7., if dark { 0x202533 } else { 0xfafbfe }, 0.92);
                self.p.fill(
                    [mini[0], mini[1], 24., mini[3]],
                    7.,
                    if dark { 0x171b27 } else { 0xeef1f7 },
                    0.85,
                );
                for (j, c) in [0xff5f57, 0xfebc2e, 0x28c840].into_iter().enumerate() {
                    self.p.fill(
                        [mini[0] + 6. + j as f32 * 6., mini[1] + 6., 3.5, 3.5],
                        1.75,
                        c,
                        1.,
                    );
                }
                for (j, lw) in [34., 26., 38.].into_iter().enumerate() {
                    self.p.fill(
                        [mini[0] + 30., mini[1] + 12. + j as f32 * 9., lw, 4.],
                        2.,
                        if dark { WHITE } else { 0x3b4254 },
                        0.2,
                    );
                }
                if mode == Theme::System {
                    self.p.unclip();
                }
            }
            self.p.rim(
                [b[0] + 0.4, b[1] + 0.4, b[2] - 0.8, b[3] - 0.8],
                11.6,
                WHITE,
                0.45,
                0.75,
            );
            if mode == self.ui.profile.theme {
                self.p.rim(
                    [x - 2.5, 55.5, 137., 91.],
                    14.,
                    if self.p.contrast { WHITE } else { 0x0a84ff },
                    1.,
                    2.,
                );
            }
            self.p
                .typeface([x, 149., 132., 20.], label, 12.5, ink, true, 500);
        }
        self.card([16., 182., 432., 204.], 16.);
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
            let y = 186. + 49. * i as f32;
            let hot = self.hit(
                [24., y, 416., 48.],
                Cmd::Preference(i),
                &format!("{label} {}", if on { "on" } else { "off" }),
            );
            if i > 0 {
                self.p.fill(
                    [64., y, 368., 0.75],
                    0.,
                    ink,
                    if self.p.dark { 0.1 } else { 0.08 },
                );
            }
            let icon = [30., y + 11., 26., 26.];
            self.p
                .fill(icon, 7., [0x0a84ff, 0x8f51ea, 0x28a769, 0x007aff][i], 1.);
            self.p.symbol(icon, 25 + i as i32, WHITE);
            self.p
                .typeface([66., y, 310., 48.], label, 13., ink, false, 500);
            let state = self.ui.fx.switches[i];
            let rail = [392., y + 13.5, 38., 21.];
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
                self.p.fill(rail, 10.5, 0x242838, 0.22);
            }
            let lift = if self.ui.fx.instant {
                0.
            } else {
                (state.velocity.abs() * 72. + if hot { 0.14 } else { 0. }).min(1.)
            };
            let center = 402.5 + 17. * state.value;
            self.p
                .fill([center - 8.5, y + 16.5, 17., 17.], 8.5, 0, 0.16);
            self.p
                .fill([center - 8.5, y + 15.5, 17., 17.], 8.5, WHITE, 1.);
            if self.ui.profile.transparency && lift > 0. {
                self.p.lens(
                    [center - 11. - lift * 3., y + 12., 22. + lift * 6., 24.],
                    lift,
                    1.,
                    12.,
                );
            }
        }
        self.button(
            [16., 404., 116., 34.],
            Cmd::Settings,
            "All Settings…",
            false,
        );
        self.button(
            [368., 404., 80., 34.],
            Cmd::Tab(Tab::Controls),
            "Done",
            true,
        );
        let _ = soft;
    }

    pub(super) fn controls(&mut self) {
        let ink = self.ink();
        let soft = self.secondary();
        let s = self.ui.snap.clone();
        self.card([16., 52., 174., 138.], 16.);
        for (i, (label, detail, uri)) in [
            ("Wi-Fi", s.wifi.as_str(), "ms-settings:network-wifi"),
            ("Bluetooth", s.bluetooth.as_str(), "ms-settings:bluetooth"),
            ("Airplane", "", "ms-settings:network-airplanemode"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 58. + 42. * i as f32;
            self.hit([20., y, 166., 40.], open(uri), &format!("{label} settings"));
            let icon = [28., y + 5., 30., 30.];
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
                .typeface([66., y + 4., 114., 17.], label, 12.5, ink, false, 600);
            self.p.typeface(
                [66., y + 20., 114., 16.],
                if detail.is_empty() { "Off" } else { detail },
                10.5,
                soft,
                false,
                400,
            );
        }
        let focus = [202., 52., 170., 64.];
        self.card(focus, 16.);
        self.hit(focus, open("ms-settings:quiethours"), "Focus settings");
        self.p
            .component([214., 69., 30., 30.], Component::Moon, self.p.dark);
        self.p.symbol([214., 69., 30., 30.], 3, WHITE);
        self.p
            .typeface([252., 67., 88., 18.], "Focus", 12.5, ink, false, 600);
        self.p
            .typeface([252., 84., 88., 15.], "Settings", 10.5, soft, false, 400);
        self.p
            .text([344., 52., 20., 64.], "\u{e76c}", 11., soft, true);
        let mirror = [202., 126., 170., 64.];
        self.card(mirror, 16.);
        self.hit(
            mirror,
            open("ms-settings:display"),
            "Screen mirroring settings",
        );
        self.p.symbol([212., 142., 34., 32.], 5, ink);
        self.p
            .typeface([252., 141., 112., 17.], "Screen", 12.5, ink, false, 600);
        self.p
            .typeface([252., 157., 112., 17.], "Mirroring", 12.5, ink, false, 600);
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
            let y = 202. + 74. * i as f32;
            self.card([16., y, 356., 62.], 16.);
            self.hit(
                [24., y + 2., 340., 24.],
                open(uri),
                &format!("{name} settings"),
            );
            self.p
                .typeface([30., y + 6., 200., 18.], name, 12., ink, false, 600);
            let icon = [26., y + 30., 28., 24.];
            if i == 0 {
                self.p.symbol(icon, 6, ink);
            } else {
                self.p.text(
                    icon,
                    if s.muted { "\u{e74f}" } else { "\u{e767}" },
                    14.,
                    ink,
                    true,
                );
            }
            if let Some(level) = level {
                let value = self
                    .ui
                    .drag
                    .as_ref()
                    .filter(|(c, _)| c == &cmd)
                    .map_or(level as f32 / 100., |(_, v)| *v);
                self.p.typeface(
                    [306., y + 6., 52., 18.],
                    &format!("{:.0}%", 100. * value),
                    11.,
                    soft,
                    true,
                    500,
                );
                self.hit(
                    icon,
                    if i == 0 { open(uri) } else { Cmd::Mute },
                    if i == 0 {
                        "Display settings"
                    } else {
                        "Mute or unmute"
                    },
                );
                self.slider([58., y + 30., 300., 24.], value, cmd, name);
            } else {
                self.button(
                    [58., y + 29., 300., 26.],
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
            let x = 58. + 90.6 * i as f32;
            self.hit([x - 36., 346., 72., 62.], cmd, label);
            let b = [x - 21., 348., 42., 42.];
            self.card(b, 21.);
            self.p.symbol(b, symbol, ink);
            self.p
                .typeface([x - 40., 392., 80., 16.], label, 11., ink, true, 500);
        }
    }
}
