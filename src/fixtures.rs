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
    ui.snap.wifi = "On".into();
    ui.snap.bluetooth = "On".into();
    ui.timers = vec![Timer {
        id: 1,
        title: "Timer".into(),
        deadline: 0,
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
            paint.end().unwrap();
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
}
#[test]
fn concurrent_activity_preemption() {
    let mut ui = Ui::new(Profile::default());
    ui.snap.track = Some(Track::default());
    ui.timers.push(Timer {
        id: 2,
        title: "Timer".into(),
        deadline: 0,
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
        (WING, 440, 592, "quick-controls.png"),
    ] {
        let frame = paint.begin(w, h, 1.).unwrap();
        ui.draw(&mut paint, layer, w as f32, h as f32);
        paint.end().unwrap();
        frame.capture(&dir.join(file)).unwrap();
        assert!(!ui.hits[layer].is_empty());
        assert!(ui.hits[layer].iter().all(|a| !a.name.is_empty()));
    }
    assert!(ui.hits[WIDGET].iter().any(|a| a.action == Cmd::Photo));
    assert!(ui.hits[WING].iter().any(|a| a.action == Cmd::Brightness));
    ui.profile.presentation = true;
    let _frame = paint.begin(400, 386, 1.).unwrap();
    ui.draw(&mut paint, WIDGET, 400., 386.);
    paint.end().unwrap();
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
    for (theme, panel, dark) in [
        ("coast", WIDGET, false),
        ("wave", WING, false),
        ("coast", WING, true),
        ("wave", WING, true),
    ] {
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
        let panel_rect = if panel == WIDGET {
            (WIDGET, 26, 57, 400, 386)
        } else {
            (WING, w - 456, 34, 440, 592)
        };
        for (layer, x, y, width, height) in [
            (TOP, 0, 0, w, 33),
            (PILL, w / 2 - 47, 7, 94, 19),
            (DOCK, 0, h - 108, w, 100),
            panel_rect,
        ] {
            paint.view = View {
                origin: [x, y],
                screen: [w, h],
                scale: 1.,
                over_desktop: true,
                pointer: None,
            };
            let frame = paint.begin(width, height, 1.).unwrap();
            ui.draw(&mut paint, layer, width as f32, height as f32);
            paint.end().unwrap();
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
