use super::*;

impl Scene<'_> {
    pub(super) fn live(&mut self) {
        let ink = self.ink();
        let soft = self.secondary();
        if !matches!(self.ui.input, Input::None | Input::Search) {
            let label = match self.ui.input {
                Input::Timer => "Timer duration in minutes and name",
                Input::Folder => "Folder name",
                _ => "Download link (HTTPS)",
            };
            self.card([17., 74., 498., 235.], 22.);
            self.title([36., 85., 460., 37.], label, 20., false);
            let field = [36., 135., 460., 48.];
            self.card(field, 18.);
            self.p.rim(field, 18., 0x007aff, 1., 2.);
            self.hit(field, Cmd::Input, label);
            let tail = self
                .ui
                .entry
                .chars()
                .rev()
                .take(48)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<String>();
            self.p
                .text([50., 135., 431., 48.], &format!("{tail}│"), 16., ink, false);
            self.button([352., 206., 144., 44.], Cmd::Submit, "Continue", true);
            self.button([36., 206., 132., 44.], Cmd::Tab(Tab::Live), "Cancel", false);
            self.p.text(
                [32., 259., 468., 30.],
                "Enter to confirm    •    Esc to go back",
                15.,
                soft,
                true,
            );
            return;
        }
        self.card([17., 73., 498., 220.], 22.);
        let art = [33., 88., 162., 148.];
        if let Some(t) = self.ui.snap.track.clone().filter(|_| !self.ui.private()) {
            if !self.p.image("art", art) {
                self.p.image("29", [40., 88., 148., 148.]);
            }
            self.title([213., 91., 286., 38.], &t.title, 28., false);
            self.p
                .typeface([214., 127., 284., 30.], &t.artist, 21., soft, false, 500);
            for (i, (enabled, kind, cmd, label)) in [
                (t.prev, 10, Cmd::Media(0), "Previous"),
                (
                    t.toggle,
                    if t.playing { 11 } else { 13 },
                    Cmd::Media(1),
                    "Play or pause",
                ),
                (t.next, 12, Cmd::Media(2), "Next"),
                (true, 17, open("ms-settings:sound"), "Audio output"),
            ]
            .into_iter()
            .enumerate()
            {
                let b = [217. + 74. * i as f32, 163., 60., 60.];
                if enabled {
                    self.hit(b, cmd, label);
                }
                self.p.symbol(b, kind, if enabled { ink } else { 0x92959f });
            }
            if t.length > 0 {
                let frac = (t.pos as f32 / t.length as f32).min(1.);
                if t.seek {
                    self.slider([36., 242., 462., 26.], frac, Cmd::Seek, "Seek");
                } else {
                    self.p.fill([36., 253., 462., 5.], 2.5, ink, 0.15);
                    self.p.fill([36., 253., 462. * frac, 5.], 2.5, ink, 0.58);
                }
                self.p
                    .text([37., 262., 112., 21.], &elapsed(t.pos), 15., soft, false);
                self.p
                    .text([431., 262., 79., 21.], &elapsed(t.length), 15., soft, true);
            }
        } else {
            self.p.image("29", [43., 128., 106., 106.]);
            self.title([172., 108., 326., 37.], "Now Playing", 26., false);
            let msg = if !self.ui.status.is_empty() {
                &self.ui.status
            } else if self.ui.private() {
                "Private previews hidden"
            } else if self.ui.profile.media {
                "Waiting for a media session"
            } else {
                "Enable media access in Settings"
            };
            self.p.text([172., 149., 324., 30.], msg, 16., soft, false);
            self.button([172., 200., 149., 42.], Cmd::Settings, "Settings", false);
        }
        self.activities();
        for (i, (label, cmd)) in [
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
            let x = 17. + 127.8 * i as f32;
            let b = [x, 430., 115., 70.];
            self.card(b, 18.);
            self.hit(b, cmd, label);
            self.p
                .symbol([x + 35.5, 431., 44., 44.], 20 + i as i32, ink);
            self.p
                .typeface([x, 467., 115., 24.], label, 15., ink, true, 500);
        }
        let dock = self.ui.dock_apps();
        let shelf: Vec<_> = dock
            .iter()
            .filter(|a| !matches!(a.icon, Some(0 | 43 | 47)))
            .take(6)
            .collect();
        self.card([30., 517., 472., 83.], 31.);
        for (i, a) in shelf.iter().enumerate() {
            let x = 266. + (i as f32 - (shelf.len() as f32 - 1.) * 0.5) * 75. - 28.;
            self.hit([x - 6., 525., 68., 67.], Cmd::App(a.name.clone()), &a.name);
            self.p.fill([x, 535., 56., 55.], 15., 0, 0.12);
            self.icon(a, x, 531., 56.);
        }
    }

    fn activities(&mut self) {
        let ink = self.ink();
        let soft = self.secondary();
        let tasks: Vec<_> = self
            .ui
            .items()
            .into_iter()
            .filter(|a| a.id != "media")
            .collect();
        self.ui.live_page = self.ui.live_page.min(tasks.len().saturating_sub(1));
        self.card([17., 306., 498., 111.], 20.);
        let Some(a) = tasks.get(self.ui.live_page) else {
            self.p.symbol([44., 328., 64., 64.], 24, soft);
            self.title([124., 322., 364., 34.], "Live activities", 21., false);
            let msg = if self.ui.snap.status.is_empty() {
                "Start a timer, focus session or download"
            } else {
                &self.ui.snap.status
            };
            self.p.text([124., 359., 371., 30.], msg, 16., soft, false);
            return;
        };
        let many = tasks.len() > 1;
        let shift = if many { 10. } else { 0. };
        let timer = self
            .ui
            .timers
            .iter()
            .find(|t| t.id.to_string() == a.id)
            .map(|t| {
                (
                    t.id,
                    t.paused.is_some(),
                    t.remaining(now()) as f32 / t.duration.max(1) as f32,
                )
            });
        let primary = [377., 336., 50., 50.];
        let cancel = [451., 341., 40., 40.];
        self.hit(
            [30., 314., 330., if many { 70. } else { 92. }],
            Cmd::Activity(a.id.clone()),
            &a.label,
        );
        if let Some((id, paused, fraction)) = timer {
            let orange = 0xff8400;
            self.p.rim([42., 321., 81., 81.], 40.5, orange, 0.21, 7.);
            let count = (fraction.clamp(0., 1.) * 164.).round() as usize;
            for i in 0..count {
                let theta = i as f32 * std::f32::consts::TAU / 164.;
                self.p.fill(
                    [
                        78.5 + 40.5 * theta.sin(),
                        357.5 - 40.5 * theta.cos(),
                        8.,
                        8.,
                    ],
                    4.,
                    orange,
                    1.,
                );
            }
            self.p.symbol([54., 331., 57., 57.], 24, ink);
            self.title([146., 319. - shift, 220., 27.], &a.label, 19., false);
            self.p.typeface(
                [143., 339. - shift, 227., 61.],
                &a.detail,
                if a.detail.len() > 7 { 37. } else { 48. },
                ink,
                false,
                400,
            );
            if a.detail != "00:00" {
                self.hit(primary, Cmd::Toggle(id), "Pause or resume");
                self.p.fill(primary, 25., orange, 1.);
                self.p.symbol(primary, if paused { 13 } else { 11 }, WHITE);
            }
            self.hit(cancel, Cmd::Cancel(id), "Remove timer");
            self.p.fill(cancel, 20., ink, 0.08);
            self.p.symbol(cancel, 29, ink);
        } else {
            self.title([39., 326. - shift, 318., 31.], &a.label, 20., false);
            self.p
                .text([39., 358. - shift, 318., 30.], &a.detail, 16., soft, false);
            match a.id.as_str() {
                "transfer" => {
                    if let Some(state) = self
                        .ui
                        .download
                        .as_ref()
                        .map(Download::state)
                        .filter(|&s| s < 2)
                    {
                        self.hit(primary, Cmd::Transfer(false), "Pause or resume");
                        self.p
                            .symbol(primary, if state == 1 { 13 } else { 11 }, ink);
                    }
                    self.hit(cancel, Cmd::Transfer(true), "Cancel or dismiss");
                    self.p.symbol(cancel, 29, ink);
                }
                "record" => self.button([369., 339., 132., 43.], Cmd::Record, "Stop & save", true),
                _ => self.button(
                    [383., 339., 113., 43.],
                    Cmd::Activity(a.id.clone()),
                    "Open",
                    false,
                ),
            }
        }
        if many {
            let page = self.ui.live_page;
            self.p.text(
                [218., 386., 96., 24.],
                &format!("{} / {}", page + 1, tasks.len()),
                14.,
                soft,
                true,
            );
            if page > 0 {
                self.glyph(
                    [176., 385., 40., 26.],
                    Cmd::Page(-1),
                    "\u{e76b}",
                    "Previous activity",
                );
            }
            if page + 1 < tasks.len() {
                self.glyph(
                    [316., 385., 40., 26.],
                    Cmd::Page(1),
                    "\u{e76c}",
                    "Next activity",
                );
            }
        }
    }
}
