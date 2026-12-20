use crate::{family_stand_in::Processes, Family, RootBirth};
use procio::LiveProcess;
use std::collections::BTreeMap;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn look_drops_exited_and_reused_processes() {
    let cases = [
        ("an exited pid is dropped", vec![], vec![(10, 1, 50)], vec![]),
        (
            "the children of a reused pid do not join",
            vec![(11, 500), (12, 11)],
            vec![(10, 1, 50), (11, 500, 200), (12, 11, 210)],
            vec![],
        ),
        (
            "the children of a reused root pid do not join",
            vec![(10, 700), (11, 1), (14, 10)],
            vec![(10, 700, 300), (11, 1, 100), (14, 10, 310)],
            vec![(11, UNIX_EPOCH + Duration::from_secs(100))],
        ),
    ];
    let mut failed = false;
    for (name, rows, lives, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let mut family = Family {
                procs: Processes {
                    rows: vec![(11, 10)],
                    lives: [
                        (10, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(50), parent: 1 }),
                        (11, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(100), parent: 10 }),
                    ].into(),
                    ..Default::default()
                },
                ..Default::default()
            };
            family.look(10);
            assert_eq!(family.seen, BTreeMap::from([(11, UNIX_EPOCH + Duration::from_secs(100))]), "{name}");
            family.procs.rows = rows;
            family.procs.lives = lives.into_iter().map(|(pid, parent, born)| {
                (pid, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(born), parent })
            }).collect();
            family.look(10);
            assert_eq!(family.seen, BTreeMap::from_iter(expected), "{name}");
        });
        failed |= result.is_err();
    }
    assert!(!failed, "one or more look cases failed");
}

#[test]
fn look_admits_nobody_under_a_reaped_root() {
    let mut family = Family {
        procs: Processes {
            rows: vec![(14, 10)],
            lives: [
                (10, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(300), parent: 700 }),
                (14, LiveProcess { born: UNIX_EPOCH + Duration::from_secs(310), parent: 10 }),
            ].into(),
            ..Default::default()
        },
        root: RootBirth::Gone,
        ..Default::default()
    };
    family.look(10);
    assert!(family.seen.is_empty());
    assert_eq!(family.root, RootBirth::Gone);
}
