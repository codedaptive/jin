#![cfg(unix)]

use crate::{family_stand_in::Processes, Family};
use procio::LiveProcess;
use std::collections::BTreeMap;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn term_does_not_signal_a_recycled_pid() {
    for (name, rows, lives, expected) in [(
        "a recycled pid is never signalled",
        vec![(11, 500)],
        vec![(11, 500, 200)],
        vec![],
    )] {
        let mut family = Family {
            procs: Processes {
                rows: vec![(11, 10)],
                lives: [(11, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(100), parent: 10 })].into(),
                ..Default::default()
            },
            seen: BTreeMap::new(),
        };
        family.look(10);
        family.procs.rows = rows;
        family.procs.lives = lives.into_iter().map(|(pid, parent, born)| {
            (pid, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(born), parent })
        }).collect();
        family.term(10);
        assert_eq!(*family.procs.sent.borrow(), expected, "{name}");
    }
}
