use crate::{
    apps::{App, PACK},
    ui::*,
};
use island::{model::*, paint::*, providers::Track};
use std::{fs, path::Path};

#[test]
fn rendering_and_accessible_hit_targets() {
    let root = Path::new("assets/rendered");
    let dir = Path::new("evidence");
    fs::create_dir_all(dir).unwrap();
    let mut paint = Paint::new().unwrap();
    paint
        .insert(
            "calendar-face",
            Pixels::file(Path::new("assets/rendered/calendar-face.png"), 128).unwrap(),
        )
        .unwrap();
    let mut ui = Ui::new(Profile::default());
    ui.apps = PACK
        .iter()
        .enumerate()
        .map(|(id, label)| App {
            name: label.to_string(),
            target: String::new(),
            icon: Some(id),
        })
        .collect();
    for id in 0..48 {
        let key = format!("{id:02}");
        let tex = Pixels::file(&root.join(format!("{key}.png")), 128).unwrap();
        paint.insert(&key, tex).unwrap();
        let ico = fs::read(root.join(format!("{key}.ico"))).unwrap();
        assert_eq!(&ico[0..6], &[0, 0, 1, 0, 7, 0]);
    }
    ui.snap.track = Some(Track {
        title: "Afterglow".into(),
        artist: "Luna Vale".into(),
        playing: true,
        pos: 84,
        length: 206,
        toggle: true,
        prev: true,
        next: true,
        seek: true,
    });
    ui.snap.volume = Some(45);
    ui.brightness = Some(58);
    ui.snap.wifi = "On".into();
    ui.snap.bluetooth = "On".into();
    ui.timers = vec![Timer {
        id: 1,
        title: "Timer".into(),
        deadline: 0,
        duration: 1200,
        paused: Some(768),
        alerted: false,
    }];
    ui.motion.show(true, 0);
    ui.motion.tick(300, &ui.profile);
    for tab in [Tab::Live, Tab::Controls, Tab::Apps] {
        ui.motion.select(tab, 400);
        ui.ms = 1000;
        for dpi in [100, 125, 150, 200] {
            let scale = dpi as f32 / 100.;
            let (w, h) = ui.size(1440., 900.);
            let frame = paint
                .begin((w * scale) as i32, (h * scale) as i32, scale)
                .unwrap();
            ui.draw(&mut paint, PILL, w, h);
            paint.end(&frame).unwrap();
            for hit in &ui.hits[PILL] {
                assert!(!hit.name.trim().is_empty());
                let [x, y, a, b] = hit.b;
                assert!(
                    x >= 0.
                        && y >= 0.
                        && x + a <= w + 1.
                        && y + b <= h + 1.
                        && a >= 20.
                        && b >= 20.,
                    "{hit:?}"
                );
            }
            if tab == Tab::Apps {
                assert_eq!(
                    ui.hits[PILL]
                        .iter()
                        .filter(|h| matches!(h.action, Cmd::App(_)))
                        .count(),
                    48
                )
            }
            let path = dir.join(format!("{tab:?}-{dpi}.png"));
            frame.capture(&path).unwrap();
            let im = image::open(path).unwrap().into_rgba8();
            assert_eq!(im.get_pixel(0, 0)[3], 0);
            assert_eq!(im.get_pixel(im.width() / 2, im.height() / 2)[3], 255);
            assert!(im.pixels().any(|p| p[0] > 200 && p[1] > 200 && p[2] > 200));
        }
    }
    let coast = Path::new("assets/home/coast.png");
    paint
        .insert("coast", Pixels::file(coast, 1920).unwrap())
        .unwrap();
    paint
        .insert("art", Pixels::file(coast, 360).unwrap().rounded(0.14))
        .unwrap();
    for dark in [false, true] {
        ui.windows_dark = dark;
        let mode = if dark { "dark" } else { "light" };
        for (name, tab, customize) in [
            ("Apps", Tab::Apps, false),
            ("Live", Tab::Live, false),
            ("Controls", Tab::Controls, false),
            ("Appearance", Tab::Controls, true),
        ] {
            ui.motion.select(tab, 1200);
            ui.customize = customize;
            ui.advance(true, &mut [false; 6]);
            ui.fx.instant = false;
            let (w, h) = ui.size(1600., 1000.);
            paint.view = View {
                scale: 1.,
                screen: [1600, 1000],
                origin: [(1600 - w as i32) / 2, 5],
                over_desktop: true,
                pointer: None,
            };
            let frame = paint.begin(w as i32, h as i32, 1.).unwrap();
            ui.draw(&mut paint, PILL, w, h);
            paint.end(&frame).unwrap();
            frame
                .capture(&dir.join(format!("{name}-{mode}.png")))
                .unwrap();
            assert_eq!(paint.dark, dark);
            for hit in &ui.hits[PILL] {
                let [x, y, a, b] = hit.b;
                assert!(
                    x >= 0. && y >= 0. && x + a <= w + 0.1 && y + b <= h + 0.1,
                    "{hit:?}"
                );
                assert_eq!(
                    ui.hits[PILL]
                        .iter()
                        .filter(|other| other.contains(x + a / 2., y + b / 2.))
                        .count(),
                    1,
                    "{hit:?}"
                );
            }
            if tab == Tab::Apps {
                assert_eq!((w, h), (912., 710.));
            }
        }
    }
    ui.motion.select(Tab::Apps, 1400);
    ui.customize = false;
    for (screen, zoom) in [
        ([460, 630], false),
        ([720, 660], false),
        ([1600, 1000], true),
    ] {
        ui.zoomed = zoom;
        ui.advance(true, &mut [false; 6]);
        paint.view.screen = screen;
        let (w, h) = ui.size(screen[0] as f32, screen[1] as f32);
        let frame = paint.begin(w.round() as i32, h.round() as i32, 1.).unwrap();
        ui.draw(&mut paint, PILL, w, h);
        paint.end(&frame).unwrap();
        assert_eq!(ui.pages > 1, !zoom);
        for hit in &ui.hits[PILL] {
            let [x, y, a, b] = hit.b;
            assert!(
                x >= 0. && y >= 0. && x + a <= w + 0.1 && y + b <= h + 0.1,
                "{hit:?}"
            );
        }
    }
}
#[test]
fn concurrent_activity_preemption() {
    let mut ui = Ui::new(Profile::default());
    ui.snap.track = Some(Track::default());
    ui.timers.push(Timer {
        id: 2,
        title: "Timer".into(),
        deadline: 0,
        duration: 1200,
        paused: Some(120),
        alerted: false,
    });
    ui.download = Some(Default::default());
    ui.snap.notices.push(Activity {
        id: "call".into(),
        provider: "Fixture".into(),
        timestamp: 123,
        priority: 100,
        private: true,
        label: "Test call".into(),
        detail: String::new(),
        actions: vec![],
    });
    assert_eq!(ui.compact()[0].id, "call");
    assert_eq!(ui.items().len(), 4);
    ui.snap.notices.clear();
    assert_eq!(ui.compact()[0].id, "2");
    ui.dismissed.push("2".into());
    assert_eq!(ui.items().len(), 3);
    assert_eq!(ui.compact()[0].id, "transfer");
}
#[test]
fn motion_cycles() {
    let mut m = Motion::default();
    let p = Profile::default();
    for i in 0..100 {
        let ts = i * 500;
        m.show(true, ts);
        m.tick(ts + 220, &p);
        assert_eq!(m.value, 1.);
        m.show(false, ts + 230);
        m.tick(ts + 400, &p);
        assert_eq!(m.value, 0.)
    }
}

// Run separately in release mode on the hosted runner. This measures drawing
// into a DIB, including allocation and cleanup, without changing the desktop.
#[test]
#[ignore = "release-only hosted drawing measurement"]
fn measure_island_frames() {
    use std::time::Instant;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};
    let handles = || {
        let mut count = 0;
        unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut count).unwrap() };
        count
    };
    let mut ui = Ui::new(Profile::default());
    ui.motion.tab = Tab::Controls;
    ui.snap.volume = Some(45);
    ui.brightness = Some(70);
    let mut p = Paint::new().unwrap();
    let mut samples = Vec::new();
    let mut before = 0;
    let mut first = Vec::new();
    for cycle in 0..=100 {
        let start = 1000 + cycle * 500;
        for (open, ts, duration) in [
            (true, start, ui.profile.expand),
            (false, start + 250, ui.profile.fold),
        ] {
            ui.motion.show(open, ts);
            for frame in 1..=(duration * 60).div_ceil(1000) {
                let time = Instant::now();
                ui.ms = ts + ((frame * 1000).div_ceil(60)).min(duration);
                ui.motion.tick(ui.ms, &ui.profile);
                let (w, h) = ui.size(1920., 1080.);
                let canvas = p.begin(w.round() as i32, h.round() as i32, 1.).unwrap();
                ui.draw(&mut p, PILL, w, h);
                p.end(&canvas).unwrap();
                drop(canvas);
                let ms = time.elapsed().as_secs_f64() * 1000.;
                if cycle != 0 {
                    samples.push(ms);
                    if frame == 1 && open {
                        first.push(ms)
                    }
                }
            }
            assert_eq!(ui.motion.value, if open { 1. } else { 0. });
        }
        if cycle == 0 {
            before = handles()
        }
    }
    let after = handles();
    samples.sort_by(f64::total_cmp);
    first.sort_by(f64::total_cmp);
    let report = serde_json::json!({
        "description":"Release Direct2D offscreen Controls, 1920x1080 logical desktop, 100% scale, 60 Hz simulated clock. One warmup and 100 measured cycles. No compositor or input latency measurement.",
        "cycles":100,"frames":samples.len(),
        "p95DrawMs":samples[(samples.len()*95).div_ceil(100)-1],
        "p95FirstDrawMs":first[94],
        "drawsOver16_67ms":samples.iter().filter(|&&ms| ms>1000./60.).count(),
        "warmHandles":before,"endHandles":after
    });
    fs::create_dir_all("evidence").unwrap();
    fs::write(
        "evidence/frames.json",
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}
#[test]
fn home_widgets_and_quick_controls() {
    let mut ui = Ui::new(Profile::default());
    ui.profile.coast = true;
    ui.profile.widgets = true;
    ui.profile.widget_photo = true;
    ui.snap.volume = Some(42);
    ui.brightness = Some(70);
    ui.weather = Some(island::transfer::Forecast {
        place: "Sunnyvale".into(),
        temperature: "69°F".into(),
        range: "H:76°  L:58°".into(),
        condition: "Clear".into(),
        observed: island::now(),
        sunny: true,
    });
    let mut paint = Paint::new().unwrap();
    paint
        .insert(
            "calendar-face",
            Pixels::file(Path::new("assets/rendered/calendar-face.png"), 128).unwrap(),
        )
        .unwrap();
    let dir = Path::new("evidence");
    fs::create_dir_all(dir).unwrap();
    paint
        .insert(
            "photo",
            Pixels::file(Path::new("assets/home/photo.png"), 880)
                .unwrap()
                .rounded(0.13),
        )
        .unwrap();
    for (layer, w, h, file) in [
        (WIDGET, 400, 386, "widgets.png"),
        (WING, PANEL_W as i32, PANEL_H as i32, "quick-controls.png"),
    ] {
        let frame = paint.begin(w, h, 1.).unwrap();
        ui.draw(&mut paint, layer, w as f32, h as f32);
        paint.end(&frame).unwrap();
        frame.capture(&dir.join(file)).unwrap();
        assert!(!ui.hits[layer].is_empty());
        assert!(ui.hits[layer].iter().all(|a| !a.name.is_empty()));
    }
    assert!(ui.hits[WIDGET].iter().any(|a| a.action == Cmd::Photo));
    assert!(ui.hits[WING].iter().any(|a| a.action == Cmd::Brightness));
    ui.profile.presentation = true;
    let frame = paint.begin(400, 386, 1.).unwrap();
    ui.draw(&mut paint, WIDGET, 400., 386.);
    paint.end(&frame).unwrap();
    assert!(
        ui.hits[WIDGET]
            .iter()
            .all(|hit| matches!(hit.action, Cmd::Month(_)))
    );
}

#[test]
fn composed_desktop_presets() {
    let dir = Path::new("evidence");
    fs::create_dir_all(dir).unwrap();
    let mut paint = Paint::new().unwrap();
    paint
        .insert(
            "calendar-face",
            Pixels::file(Path::new("assets/rendered/calendar-face.png"), 128).unwrap(),
        )
        .unwrap();
    let mut ui = Ui::new(Profile::default());
    ui.apps = PACK
        .iter()
        .enumerate()
        .map(|(id, name)| App {
            name: name.to_string(),
            target: String::new(),
            icon: Some(id),
        })
        .collect();
    ui.snap.wifi = "On".into();
    ui.snap.bluetooth = "On".into();
    ui.snap.network = "Home".into();
    ui.snap.track = Some(Track {
        title: "Afterglow".into(),
        artist: "Luna Vale".into(),
        playing: true,
        toggle: true,
        prev: true,
        next: true,
        ..Default::default()
    });
    ui.snap.volume = Some(45);
    ui.brightness = Some(70);
    ui.snap.battery = "84%".into();
    ui.weather = Some(island::transfer::Forecast {
        place: "Sunnyvale".into(),
        temperature: "69°F".into(),
        range: "H:76°  L:58°".into(),
        condition: "Clear".into(),
        observed: island::now(),
        sunny: true,
    });
    ui.profile.widget_photo = true;
    for i in 0..48 {
        let key = format!("{i:02}");
        let src = Path::new("assets/rendered").join(format!("{key}.png"));
        paint
            .insert(&key, Pixels::file(&src, 128).unwrap())
            .unwrap();
    }
    paint
        .insert(
            "photo",
            Pixels::file(Path::new("assets/home/photo.png"), 880)
                .unwrap()
                .rounded(0.13),
        )
        .unwrap();
    for (theme, dark) in [
        ("coast", false),
        ("wave", false),
        ("coast", true),
        ("wave", true),
    ] {
        ui.profile.coast = theme == "coast";
        ui.profile.widgets = ui.profile.coast;
        ui.detached = true;
        ui.windows_dark = dark;
        paint
            .insert(
                theme,
                Pixels::file(&Path::new("assets/home").join(format!("{theme}.png")), 1920).unwrap(),
            )
            .unwrap();
        let mut desktop = image::open(format!("assets/home/{theme}.png"))
            .unwrap()
            .to_rgba8();
        let w = desktop.width() as i32;
        let h = desktop.height() as i32;
        if !ui.profile.coast {
            let frame = paint.begin(w, h, 1.).unwrap();
            ui.draw(&mut paint, BACK, w as f32, h as f32);
            paint.end(&frame).unwrap();
            frame
                .capture(&dir.join(if dark {
                    "preview-card-dark.png"
                } else {
                    "preview-card-light.png"
                }))
                .unwrap();
            assert!(ui.hits[BACK].iter().any(|hit| hit.action == Cmd::Activate));
        }
        let (pw, ph) = ui.size(w as f32, h as f32);
        assert_eq!((pw, ph), (304., 38.));
        let dock_h = ui.profile.dock_size as i32 + 22 + 68;
        let panel_x = w - PANEL_W as i32 - 8;
        ui.tip = (w - panel_x) as f32 - controls_inset(w as f32);
        for (layer, x, y, width, height) in [
            (WIDGET, 24, 55, 400, 386),
            (TOP, 0, 0, w, 33),
            (PILL, (w - pw as i32) / 2, 5, pw as i32, ph as i32),
            (DOCK, 0, h - dock_h, w, dock_h),
            (WING, panel_x, 34, PANEL_W as i32, PANEL_H as i32),
        ] {
            if layer == WIDGET && !ui.profile.widgets {
                continue;
            }
            paint.view = View {
                origin: [x, y],
                screen: [w, h],
                scale: 1.,
                over_desktop: true,
                pointer: None,
            };
            let frame = paint.begin(width, height, 1.).unwrap();
            ui.draw(&mut paint, layer, width as f32, height as f32);
            paint.end(&frame).unwrap();
            for hit in &ui.hits[layer] {
                let [x, y, a, b] = hit.b;
                assert!(
                    x >= 0. && y >= 0. && x + a <= width as f32 && y + b <= height as f32,
                    "{hit:?}"
                );
            }
            let path = dir.join(format!("layer-{layer}.png"));
            frame.capture(&path).unwrap();
            let layer = image::open(&path).unwrap().into_rgba8();
            image::imageops::overlay(&mut desktop, &layer, i64::from(x), i64::from(y));
        }
        desktop
            .save(dir.join(format!(
                "desktop-{theme}-{}.png",
                if dark { "dark" } else { "light" }
            )))
            .unwrap();
    }
}

// Script the same state transitions and draw calls as the desktop. This does
// not issue mouse events, change a system setting or start a media session.
#[test]
#[ignore = "release-only hosted motion evidence"]
fn interaction_sequence() {
    let dir = Path::new("target/motion");
    fs::create_dir_all(dir).unwrap();
    let mut paint = Paint::new().unwrap();
    paint
        .insert(
            "calendar-face",
            Pixels::file(Path::new("assets/rendered/calendar-face.png"), 128).unwrap(),
        )
        .unwrap();
    let mut ui = Ui::new(Profile::default());
    ui.apps = PACK
        .iter()
        .enumerate()
        .map(|(i, label)| App {
            name: label.to_string(),
            target: String::new(),
            icon: Some(i),
        })
        .collect();
    let path = Path::new("assets/home/wave.png");
    let (w, h) = image::image_dimensions(path).unwrap();
    let (w, h) = (w as i32, h as i32);
    paint
        .insert("wave", Pixels::file(path, 1920).unwrap())
        .unwrap();
    for i in 0..48 {
        let key = format!("{i:02}");
        paint
            .insert(
                &key,
                Pixels::file(
                    &Path::new("assets/rendered").join(format!("{key}.png")),
                    128,
                )
                .unwrap(),
            )
            .unwrap();
    }
    ui.snap.wifi = "On".into();
    ui.snap.bluetooth = "On".into();
    ui.snap.network = "Home".into();
    ui.brightness = Some(70);
    ui.snap.volume = Some(42);
    ui.snap.track = Some(Track {
        title: "Afterglow".into(),
        artist: "Luna Vale".into(),
        playing: true,
        prev: true,
        toggle: true,
        next: true,
        pos: 83,
        length: 206,
        seek: true,
    });
    let mut timeline = vec![];
    let mut dirty = [true; 6];
    let mut last: [String; 6] = Default::default();
    for f in 0..270 {
        ui.ms = 1000 + f * 1000 / 60;
        match f {
            6..=65 => ui.hover = Some((DOCK, 4 + ((f - 6) / 6) as usize)),
            66 => {
                ui.hover = None;
                ui.motion.show(true, ui.ms);
            }
            90..=131 => ui.fx.scrub = Some(((f - 90) as f32 / 36.).min(1.)),
            132 => {
                ui.fx.scrub = None;
                ui.motion.select(Tab::Controls, ui.ms);
            }
            160 => ui.motion.show(false, ui.ms),
            177 => {
                ui.detached = true;
                dirty[TOP] = true;
            }
            205..=238 => {
                ui.drag = Some((Cmd::Volume, 0.42 + 0.39 * (f - 205) as f32 / 33.));
                dirty[WING] = true;
            }
            239 => {
                ui.drag = None;
                ui.snap.volume = Some(81);
                dirty[WING] = true;
            }
            253 => {
                ui.detached = false;
                dirty[TOP] = true;
            }
            _ => {}
        }
        let old = ui.motion.value;
        ui.motion.tick(ui.ms, &ui.profile);
        dirty[PILL] |= old != ui.motion.value || (132..=145).contains(&f);
        ui.advance(false, &mut dirty);
        let (pw, ph) = ui.size(w as f32, h as f32);
        let dock = ui.profile.dock_size as i32 + 90;
        let mut layers = vec![];
        for (i, x, y, ww, hh) in [
            (TOP, 0, 0, w, 33),
            (DOCK, 0, h - dock, w, dock),
            (
                PILL,
                (w - pw.round() as i32) / 2,
                5,
                pw.round() as i32,
                ph.round() as i32,
            ),
            (
                WING,
                w - PANEL_W as i32 - 8,
                34,
                PANEL_W as i32,
                PANEL_H as i32,
            ),
        ] {
            if i == WING && ui.fx.panel.value == 0. {
                continue;
            }
            if dirty[i] || last[i].is_empty() {
                paint.view = View {
                    origin: [x, y],
                    screen: [w, h],
                    scale: 1.,
                    over_desktop: true,
                    pointer: None,
                };
                let canvas = paint.begin(ww, hh, 1.).unwrap();
                ui.draw(&mut paint, i, ww as f32, hh as f32);
                paint.end(&canvas).unwrap();
                last[i] = format!("{f}-{i}.png");
                canvas.capture(&dir.join(&last[i])).unwrap();
                dirty[i] = false;
            }
            layers.push((last[i].clone(), x, y));
        }
        timeline.push(layers);
    }
    assert!(!ui.detached && !ui.motion.expanded);
    fs::write(
        dir.join("timeline.json"),
        serde_json::to_vec(&timeline).unwrap(),
    )
    .unwrap();
}

#[test]
fn glass_navigation_and_motion_accessibility() {
    let mut ui = Ui::new(Profile::default());
    let mut paint = Paint::new().unwrap();
    paint
        .insert(
            "calendar-face",
            Pixels::file(Path::new("assets/rendered/calendar-face.png"), 128).unwrap(),
        )
        .unwrap();
    let dir = Path::new("evidence");
    fs::create_dir_all(dir).unwrap();
    let mut dirty = [false; 6];
    ui.motion.select(Tab::Controls, 0);
    ui.motion.tick(300, &ui.profile);
    ui.customize = true;
    ui.ms = 300;
    ui.advance(true, &mut dirty);
    for (scale, file) in [(1., "preferences.png"), (2., "preferences-200.png")] {
        let frame = paint
            .begin((592. * scale) as i32, (610. * scale) as i32, scale)
            .unwrap();
        ui.draw(&mut paint, PILL, 592., 610.);
        paint.end(&frame).unwrap();
        frame.capture(&dir.join(file)).unwrap();
        assert_eq!(
            ui.hits[PILL]
                .iter()
                .filter(|v| matches!(v.action, Cmd::Mode(_)))
                .count(),
            3
        );
        assert_eq!(
            ui.hits[PILL]
                .iter()
                .filter(|v| matches!(v.action, Cmd::Preference(_)))
                .count(),
            4
        );
    }
    ui.detached = true;
    ui.fx.scrub = Some(1.45);
    ui.ms += 16;
    ui.advance(false, &mut dirty);
    assert!((1.0..1.45).contains(&ui.fx.tab.value));
    assert!(ui.fx.panel.value > 0. && ui.fx.panel.value < 1.);
    ui.fx.scrub = None;
    ui.ms += 16;
    ui.advance(true, &mut dirty);
    assert_eq!(ui.fx.tab.value, 1.);
    assert_eq!(ui.fx.panel.value, 1.);
    assert_eq!(ui.fx.press.value, 0.);
    assert!(!ui.advance(true, &mut dirty));
}
