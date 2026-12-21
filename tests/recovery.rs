use island::recovery::*;
#[derive(Default)]
struct Fake {
    bars: usize,
    key: bool,
    hidden: bool,
    paper: String,
}
impl Desktop for Fake {
    fn apply(&mut self, s: &Change, undo: bool) -> windows::core::Result<()> {
        match s {
            Change::Bar { edge } => {
                if undo {
                    self.bars &= !(1 << edge)
                } else {
                    self.bars |= 1 << edge
                }
            }
            Change::Shortcut { .. } => self.key = !undo,
            Change::Taskbar { before, applied } => {
                self.hidden = if undo { *before } else { *applied }
            }
            Change::Picture {
                before, applied, ..
            } => {
                if !undo {
                    self.paper = applied.clone()
                } else if self.paper == *applied {
                    self.paper = before.clone()
                }
            }
        }
        Ok(())
    }
}
#[test]
fn interrupted_at_every_boundary() {
    let changes = vec![
        Change::Shortcut { key: 122 },
        Change::Bar { edge: 1 },
        Change::Bar { edge: 3 },
        Change::Taskbar {
            before: false,
            applied: true,
        },
        Change::Picture {
            screen: "A".into(),
            before: String::new(),
            applied: "wave".into(),
        },
    ];
    for n in 0..=changes.len() {
        let mut d = Fake::default();
        let mut log = vec![];
        let result = transact(&mut d, changes.clone(), |steps| {
            log = steps.to_vec();
            if steps.len() > n {
                Err(windows::Win32::Foundation::E_FAIL.into())
            } else {
                Ok(())
            }
        });
        assert_eq!(result.is_ok(), n == changes.len());
        if n == changes.len() {
            d.paper = "user".into()
        }
        for _ in 0..2 {
            rollback(&mut d, &log).unwrap();
            assert!(!d.key && !d.hidden && d.bars == 0);
            assert_eq!(d.paper, if n == changes.len() { "user" } else { "" })
        }
    }
}
