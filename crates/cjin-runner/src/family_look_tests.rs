use crate::{family_stand_in::Processes, Family};
use procio::LiveProcess;
use std::collections::BTreeMap;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn look_drops_exited_and_reused_processes() {
    let cases = [
        ("an exited pid is dropped", vec![], vec![]),
        (
            "the children of a reused pid do not join",
            vec![(11, 500), (12, 11)],
            vec![(11, 500, 200), (12, 11, 210)],
        ),
    ];
    let mut failed = false;
    for (name, rows, lives) in cases {
        let result = std::panic::catch_unwind(|| {
            let mut family = Family {
                procs: Processes {
                    rows: vec![(11, 10)],
                    lives: [(11, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(100), parent: 10 })].into(),
                    #[cfg(unix)]
                    sent: Default::default(),
                },
                seen: BTreeMap::new(),
            };
            family.look(10);
            family.procs.rows = rows;
            family.procs.lives = lives.into_iter().map(|(pid, parent, born)| {
                (pid, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(born), parent })
            }).collect();
            family.look(10);
            assert_eq!(family.seen, BTreeMap::new(), "{name}");
        });
        failed |= result.is_err();
    }
    assert!(!failed, "one or more look cases failed");
}
