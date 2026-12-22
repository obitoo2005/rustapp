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
            self.card([16., 52., 384., 196.], 16.);
            self.title([30., 64., 356., 26.], label, 15., false);
            let field = [30., 98., 356., 36.];
            self.card(field, 10.);
            self.p.rim(field, 10., 0x007aff, 0.9, 1.5);
            self.hit(field, Cmd::Input, label);
            let tail = self
                .ui
                .entry
                .chars()
                .rev()
                .take(40)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<String>();
            self.p.typeface(
                [42., 98., 332., 36.],
                &format!("{tail}│"),
                13.,
                ink,
                false,
                400,
            );
            self.button([282., 152., 104., 32.], Cmd::Submit, "Continue", true);
            self.button([30., 152., 94., 32.], Cmd::Tab(Tab::Live), "Cancel", false);
            self.p.typeface(
                [30., 202., 356., 24.],
                "Enter to confirm  ·  Esc to go back",
                11.,
                soft,
                true,
                400,
            );
            return;
        }
        self.card([16., 52., 384., 152.], 16.);
        let art = [30., 66., 78., 78.];
        if let Some(t) = self.ui.snap.track.clone().filter(|_| !self.ui.private()) {
            if !self.p.image_rounded("art", art, 12.) {
                self.p.image_rounded("29", art, 12.);
            }
            self.title([122., 68., 262., 24.], &t.title, 16., false);
            self.p
                .typeface([122., 92., 262., 20.], &t.artist, 12.5, soft, false, 400);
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
                let b = [122. + 44. * i as f32, 114., 36., 32.];
                if enabled {
                    self.hit(b, cmd, label);
                }
                self.p.symbol(b, kind, if enabled { ink } else { soft });
            }
            if t.length > 0 {
                let frac = (t.pos as f32 / t.length as f32).min(1.);
                if t.seek {
                    self.slider([30., 156., 356., 22.], frac, Cmd::Seek, "Seek");
                } else {
                    self.p.fill([30., 165., 356., 4.], 2., ink, 0.14);
                    self.p.fill([30., 165., 356. * frac, 4.], 2., ink, 0.62);
                }
                self.p.typeface(
                    [30., 178., 64., 16.],
                    &elapsed(t.pos),
                    11.,
                    soft,
                    false,
                    400,
                );
                self.p.typeface(
                    [322., 178., 64., 16.],
                    &elapsed(t.length),
                    11.,
                    soft,
                    true,
                    400,
                );
            }
        } else {
            self.p.image_rounded("29", [30., 68., 76., 76.], 12.);
            self.title([122., 70., 262., 24.], "Now Playing", 16., false);
            let msg = if !self.ui.status.is_empty() {
                &self.ui.status
            } else if self.ui.private() {
                "Private previews hidden"
            } else if self.ui.profile.media {
                "Waiting for a media session"
            } else {
                "Enable media access in Settings"
            };
            self.p
                .typeface([122., 96., 262., 20.], msg, 12., soft, false, 400);
            self.button([122., 130., 96., 30.], Cmd::Settings, "Settings", false);
        }
        self.activities();
        for (i, (label, cmd)) in [
            ("Timer", Cmd::Timer),
            ("Focus 25m", Cmd::Focus),
            ("Download", Cmd::Download),
            (
                if self.ui.snap.recording.is_some() {
                    "Stop"
                } else {
                    "Record"
                },
                Cmd::Record,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 16. + 98.5 * i as f32;
            let b = [x, 310., 88.5, 50.];
            self.card(b, 14.);
            self.hit(b, cmd, label);
            self.p.symbol([x, 315., 88.5, 22.], 20 + i as i32, ink);
            self.p
                .typeface([x, 338., 88.5, 16.], label, 11., ink, true, 500);
        }
        let dock = self.ui.dock_apps();
        let shelf: Vec<_> = dock
            .iter()
            .filter(|a| !matches!(a.icon, Some(0 | 43 | 47)))
            .take(6)
            .collect();
        self.card([24., 372., 368., 52.], 20.);
        for (i, a) in shelf.iter().enumerate() {
            let x = 208. + (i as f32 - (shelf.len() as f32 - 1.) * 0.5) * 56. - 18.;
            self.hit([x - 5., 378., 46., 40.], Cmd::App(a.name.clone()), &a.name);
            self.p.fill(
                [x + 1., 382., 34., 34.],
                9.,
                0,
                if self.p.dark { 0.22 } else { 0.12 },
            );
            self.icon(a, x, 380., 36.);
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
        self.card([16., 216., 384., 82.], 16.);
        let Some(a) = tasks.get(self.ui.live_page) else {
            self.p.symbol([30., 237., 40., 40.], 24, soft);
            self.title([82., 236., 296., 22.], "Live activities", 14., false);
            let msg = if self.ui.snap.status.is_empty() {
                "Start a timer, focus session or download"
            } else {
                &self.ui.snap.status
            };
            self.p
                .typeface([82., 258., 296., 20.], msg, 11.5, soft, false, 400);
            return;
        };
        let many = tasks.len() > 1;
        let shift = if many { 7. } else { 0. };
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
        let primary = [310., 240., 34., 34.];
        let cancel = [354., 243., 28., 28.];
        self.hit(
            [24., 222., 276., if many { 52. } else { 68. }],
            Cmd::Activity(a.id.clone()),
            &a.label,
        );
        if let Some((id, paused, fraction)) = timer {
            let orange = 0xff920a;
            self.p.arc([56., 257.], 23., 1., orange, 0.20, 3.5);
            self.p.arc([56., 257.], 23., fraction, orange, 1., 3.5);
            self.p.symbol([40., 241., 32., 32.], 24, ink);
            self.p.typeface(
                [94., 228. - shift, 198., 18.],
                &a.label,
                12.,
                soft,
                false,
                600,
            );
            self.p.typeface(
                [93., 245. - shift, 200., 36.],
                &a.detail,
                if a.detail.len() > 7 { 21. } else { 26. },
                ink,
                false,
                400,
            );
            if a.detail != "00:00" {
                self.hit(primary, Cmd::Toggle(id), "Pause or resume");
                self.p.fill(primary, 17., orange, 1.);
                self.p.symbol(primary, if paused { 13 } else { 11 }, WHITE);
            }
            self.hit(cancel, Cmd::Cancel(id), "Remove timer");
            self.p
                .fill(cancel, 14., ink, if self.p.dark { 0.12 } else { 0.07 });
            self.p.symbol(cancel, 29, ink);
        } else {
            self.title([32., 234. - shift, 260., 22.], &a.label, 14., false);
            self.p.typeface(
                [32., 257. - shift, 260., 20.],
                &a.detail,
                12.,
                soft,
                false,
                400,
            );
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
                        self.p.fill(primary, 17., ink, 0.09);
                        self.p
                            .symbol(primary, if state == 1 { 13 } else { 11 }, ink);
                    }
                    self.hit(cancel, Cmd::Transfer(true), "Cancel or dismiss");
                    self.p.fill(cancel, 14., ink, 0.07);
                    self.p.symbol(cancel, 29, ink);
                }
                "record" => self.button([298., 242., 88., 30.], Cmd::Record, "Stop", true),
                _ => self.button(
                    [312., 242., 74., 30.],
                    Cmd::Activity(a.id.clone()),
                    "Open",
                    false,
                ),
            }
        }
        if many {
            let page = self.ui.live_page;
            self.p.typeface(
                [172., 274., 72., 20.],
                &format!("{} / {}", page + 1, tasks.len()),
                11.,
                soft,
                true,
                400,
            );
            if page > 0 {
                self.glyph(
                    [142., 274., 28., 20.],
                    Cmd::Page(-1),
                    "\u{e76b}",
                    "Previous activity",
                );
            }
            if page + 1 < tasks.len() {
                self.glyph(
                    [246., 274., 28., 20.],
                    Cmd::Page(1),
                    "\u{e76c}",
                    "Next activity",
                );
            }
        }
    }
}
