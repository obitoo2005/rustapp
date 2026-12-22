use crate::ui::*;
use island::{design::Spring, model::Tab};

// Independent animated properties survive reversals and pointer capture.
// Values are in logical pixels, normalized tab indices and milliseconds.
#[derive(Default)]
pub struct Effects {
    pub dock_x: Spring,
    pub dock_lift: Spring,
    pub panel: Spring,
    pub tab: Spring,
    pub scrub: Option<f32>,
    pub press: Spring,
    pub width: Spring,
    pub height: Spring,
    pub rail: Option<(Cmd, f32)>,
    pub rail_lift: Spring,
    pub instant: bool,
    pub hover: [HoverGlass; 6],
    pub pressed: Option<usize>,
    pub switches: [Spring; 4],
    prev: u64,
}
pub fn index(tab: Tab) -> f32 {
    match tab {
        Tab::Live => 0.,
        Tab::Controls => 1.,
        Tab::Apps => 2.,
    }
}
impl Ui {
    pub fn target_size(&self) -> (f32, f32) {
        if self.countdown.is_some() {
            return (488., 154.);
        }
        let (w, h) = match self.motion.tab {
            Tab::Live => (532., 610.),
            Tab::Controls if self.customize => (592., 610.),
            Tab::Controls => (494., 610.),
            Tab::Apps => (self.profile.width as f32, 710.),
        };
        if self.zoomed && (self.motion.tab == Tab::Apps || self.customize) {
            (w * 1.15, h * 1.1)
        } else {
            (w, h)
        }
    }
    pub fn advance(&mut self, reduced: bool, dirty: &mut [bool; 6]) -> bool {
        let (width, height) = self.target_size();
        let e = &mut self.fx;
        e.instant = reduced;
        let dt = self.ms.saturating_sub(e.prev).min(34) as f32;
        e.prev = self.ms;
        let immediate = reduced || self.motion.value == 0. || self.countdown.is_some();
        let mut pill = e.width.approach(width, dt, 0.044, immediate);
        pill |= e.height.approach(height, dt, 0.044, immediate);
        pill |= e.tab.approach(
            e.scrub.unwrap_or(index(self.motion.tab)),
            dt,
            0.042,
            immediate,
        );
        pill |= e
            .press
            .approach(if e.scrub.is_some() { 1. } else { 0. }, dt, 0.04, reduced);
        let mut wing = e.panel.approach(
            if self.detached { 1. } else { 0. },
            dt,
            if self.detached { 0.036 } else { 0.047 },
            reduced,
        );
        let drag = self
            .drag
            .as_ref()
            .filter(|(c, _)| matches!(c, Cmd::Volume | Cmd::Brightness));
        if let Some((c, v)) = drag {
            e.rail = Some((c.clone(), *v))
        }
        let rail = e
            .rail_lift
            .approach(if drag.is_some() { 1. } else { 0. }, dt, 0.053, reduced);
        if e.rail_lift.value == 0. && drag.is_none() {
            e.rail = None
        }
        if self.detached {
            wing |= rail
        } else {
            pill |= rail
        }
        let hot = self.hover.and_then(|(layer, i)| {
            if layer != DOCK || !self.profile.magnify || reduced {
                return None;
            }
            self.hits[DOCK].get(i).map(|h| h.b[0] + h.b[2] * 0.5)
        });
        let mut hover = false;
        for layer in [TOP, WING, WIDGET, PILL] {
            let target = self.hover.and_then(|(surface, i)| {
                if surface != layer
                    || reduced
                    || self.profile.contrast
                    || !self.profile.transparency
                {
                    return None;
                }
                let hit = self.hits[layer].get(i)?;
                if matches!(
                    hit.action,
                    Cmd::Brightness | Cmd::Volume | Cmd::Seek | Cmd::Mode(_) | Cmd::Preference(_)
                ) || (layer == PILL
                    && (matches!(hit.action, Cmd::Tab(_)) || self.motion.value < 0.98))
                {
                    return None;
                }
                Some(hit.b)
            });
            let change = e.hover[layer].advance(target, e.pressed == Some(layer), dt, reduced);
            dirty[layer] |= change;
            hover |= change;
        }
        for (state, on) in e.switches.iter_mut().zip(self.profile.preferences()) {
            pill |= state.approach(
                if on { 1. } else { 0. },
                dt,
                0.04,
                reduced || !self.customize,
            );
        }
        let mut dock = false;
        if let Some(x) = hot {
            dock |= e.dock_x.approach(x, dt, 0.033, e.dock_lift.value == 0.);
        }
        dock |= e
            .dock_lift
            .approach(if hot.is_some() { 1. } else { 0. }, dt, 0.034, reduced);
        dirty[DOCK] |= dock;
        dirty[WING] |= wing;
        dirty[PILL] |= pill;
        dock || wing || pill || hover
    }
}

#[derive(Default)]
pub struct HoverGlass {
    corners: [Spring; 4],
    strength: Spring,
    press: Spring,
}
impl HoverGlass {
    fn advance(&mut self, target: Option<[f32; 4]>, pressed: bool, dt: f32, reduced: bool) -> bool {
        let mut changed = false;
        if let Some(b) = target {
            let jump = self.strength.value == 0.
                || (b[0] - self.corners[0].value).abs() > 250.
                || (b[1] - self.corners[1].value).abs() > 140.;
            for (state, to) in self.corners.iter_mut().zip(b) {
                changed |= state.approach(to, dt, 0.044, jump);
            }
        }
        changed |=
            self.strength
                .approach(if target.is_some() { 1. } else { 0. }, dt, 0.046, reduced);
        changed |= self
            .press
            .approach(if pressed { 1. } else { 0. }, dt, 0.065, reduced);
        changed
    }
    pub fn draw(&self, p: &mut island::paint::Paint, layer: usize) {
        let t = self.strength.value;
        if t <= 0. {
            return;
        }
        let [x, y, w, h] = self.corners.map(|v| v.value);
        let lift = (self.press.value
            + 0.35 * self.corners[0].velocity.abs()
            + 0.32 * self.corners[1].velocity.abs())
        .min(1.);
        let inset = if layer == WIDGET {
            2.
        } else if layer == TOP {
            2. - lift
        } else {
            1.5 - 3.5 * lift
        };
        let radius = if h > 110. { 24. } else { (h * 0.5).min(21.) };
        let amount = if layer == WIDGET { 0.32 } else { 0.62 };
        p.lens(
            [x + inset, y + inset, w - inset * 2., h - inset * 2.],
            t * (amount + 0.26 * lift),
            0.3 + lift * 0.7,
            radius,
        );
    }
}
