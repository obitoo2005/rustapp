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
        match self.motion.tab {
            Tab::Live => (552., 418.),
            Tab::Controls => (504., 444.),
            Tab::Apps => (self.profile.width as f32, 710.),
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
        dock || wing || pill
    }
}
