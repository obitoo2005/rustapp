//! Synchronous ABI to design/desktop.cpp. No native code retains a Rust pointer.
use crate::paint::Box4;
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
}
#[repr(C)]
pub struct DockSlot {
    pub icon: Box4,
    pub hit: Box4,
}
unsafe extern "C" {
    fn follow(before: Spring, target: f32, dt: f32, frequency: f32) -> Spring;
    fn travel(from: f32, speed: f32, target: f32, duration: f32, t: f32) -> Spring;
    fn dock_slot(
        i: i32,
        count: i32,
        start: f32,
        h: f32,
        size: f32,
        cursor: f32,
        amount: f32,
    ) -> DockSlot;
}
impl Spring {
    pub fn approach(&mut self, target: f32, dt: f32, frequency: f32, instant: bool) -> bool {
        if self.value == target && self.velocity == 0. {
            return false;
        }
        *self = if instant {
            Self {
                value: target,
                velocity: 0.,
            }
        } else {
            unsafe { follow(*self, target, dt, frequency) }
        };
        true
    }
    pub fn transition(from: f32, speed: f32, target: f32, duration: f32, t: f32) -> Self {
        unsafe { travel(from, speed, target, duration, t) }
    }
}
pub fn slot(
    i: usize,
    count: usize,
    start: f32,
    h: f32,
    size: f32,
    cursor: f32,
    amount: f32,
) -> DockSlot {
    unsafe { dock_slot(i as i32, count as i32, start, h, size, cursor, amount) }
}
#[test]
fn settle_and_reverse() {
    let mut s = Spring::default();
    for _ in 0..5 {
        s.approach(100., 16., 0.034, false);
    }
    let v = s.value;
    assert!((0.0..100.).contains(&v));
    s.approach(0., 0., 0.034, false);
    assert!((s.value - v).abs() < 0.001);
    for _ in 0..50 {
        s.approach(0., 16., 0.034, false);
    }
    assert_eq!(s.value, 0.);
    s.approach(120., 1., 0.034, true);
    assert_eq!(s.value, 120.);
}
