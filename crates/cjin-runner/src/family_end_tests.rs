#![cfg(unix)]

use crate::{family_stand_in::Processes, Family};
use procio::LiveProcess;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn end_signals_only_the_live_family() {
    let cases = [
        (
            "a recycled pid is never signalled",
            vec![(11, 10)],
            vec![(10, 1, 50), (11, 10, 100)],
            vec![(11, 500)],
            vec![(10, 1, 50), (11, 500, 200)],
            vec![],
        ),
        (
            "a live descendant is still stopped",
            vec![(11, 10), (12, 11), (13, 11)],
            vec![(10, 1, 50), (11, 10, 100), (12, 11, 110), (13, 11, 120)],
            vec![(11, 10), (12, 11), (13, 1)],
            vec![(10, 1, 50), (11, 10, 100), (12, 11, 110), (13, 1, 120)],
            vec![
                (11, libc::SIGSTOP), (12, libc::SIGSTOP), (13, libc::SIGSTOP),
                (11, libc::SIGSTOP), (12, libc::SIGSTOP), (13, libc::SIGSTOP),
                (11, libc::SIGKILL), (12, libc::SIGKILL), (13, libc::SIGKILL),
            ],
        ),
        (
            "an orphan adopted by a subreaper is still stopped",
            vec![(11, 10), (12, 11)],
            vec![(10, 1, 50), (11, 10, 100), (12, 11, 110)],
            vec![(12, 900)],
            vec![(10, 1, 50), (12, 900, 110)],
            vec![(12, libc::SIGSTOP), (12, libc::SIGSTOP), (12, libc::SIGKILL)],
        ),
    ];
    let mut failed = false;
    for (name, initial_rows, initial_lives, rows, lives, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let mut family = Family {
                procs: Processes {
                    rows: initial_rows,
                    lives: initial_lives.into_iter().map(|(pid, parent, born)| {
                        (pid, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(born), parent })
                    }).collect(),
                    ..Default::default()
                },
                ..Default::default()
            };
            family.look(10);
            family.procs.rows = rows;
            family.procs.lives = lives.into_iter().map(|(pid, parent, born)| {
                (pid, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(born), parent })
            }).collect();
            family.end(10);
            assert_eq!(*family.procs.sent.borrow(), expected, "{name}");
        });
        failed |= result.is_err();
    }
    assert!(!failed, "one or more end cases failed");
}
