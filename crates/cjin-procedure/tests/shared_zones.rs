// codechi:test zit
mod stand_ins;
use stand_ins::{ran, Repo};

macro_rules! shared_zone_case {
    ($name:ident, $zone:expr, receipt = $receipt:expr, reach = $reach:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.zones.push(("s".into(), vec!["s".into()]));
            repo.shared.push("s".into());
            repo.edit("s/types.py", "1");
            repo.base = repo.states.clone();
            if $reach {
                repo.reaches.insert("s/types.py".into(), vec!["a/test_one.py".into()]);
            }
            repo.reads.insert("py:a/test_one.py::test_one".into(), vec!["s/types.py".into()]);

            if $receipt {
                let (first, proved) = repo.prove("zut", Some("a"), false, true);
                proved.unwrap_or_else(|e| panic!("{}: {e}", stringify!($name)));
                assert!(ran(&first).contains(&"py:a/test_one.py::test_one".to_string()),
                    "{}: {}", stringify!($name), first.text());
            }
            repo.edit("s/types.py", "2");
            if $receipt && $reach {
                repo.base = repo.states.clone();
            }
            let (report, proved) = repo.prove("zut", $zone, false, false);
            proved.unwrap_or_else(|e| panic!("{}: {e} {}", stringify!($name), report.text()));
            assert_eq!(ran(&report), vec!["py:a/test_one.py::test_one"],
                "{}: {}", stringify!($name), report.text());
            if !$reach {
                assert!(!report.text().contains("reads s/types.py"),
                    "{}: {}", stringify!($name), report.text());
            }
        }
    };
}

shared_zone_case!(picked_shared_change_reaches_user, None, receipt = false, reach = true);
shared_zone_case!(receipt_tracks_shared_change, None, receipt = true, reach = true);
shared_zone_case!(named_shared_zone_reaches_user, Some("s"), receipt = false, reach = true);
shared_zone_case!(recorded_shared_read_without_reach, None, receipt = true, reach = false);

#[test]
fn claimed_now_tracks_shared_zone_in_stored_node_claim() {
    use cjin_store::RegistrationIndex;

    let mut repo = Repo::new();
    repo.zones.push(("s".into(), vec!["s".into()]));
    repo.shared.push("s".into());
    repo.edit("s/types.py", "1");
    repo.base = repo.states.clone();
    let (report, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    let test = "py:top/test_all.py::test_all".to_string();
    let regs = repo.store.registrations_of(std::slice::from_ref(&test)).unwrap();
    let row = regs.by_test[&test][&regs.latest_key[&test]].iter()
        .find(|row| row.kind == cjin_rows::NODE && row.name == "zone:a")
        .expect("stored zone:a claim").clone();
    repo.with_world(|world| {
        assert_eq!(cjin_procedure::claimed_now_in(&cjin_repo::FileStates(repo.states.clone()), world.rows, world.config, &row),
            Some(row.hash.clone()));
    });
    repo.edit("s/types.py", "2");
    repo.with_world(|world| {
        assert_ne!(cjin_procedure::claimed_now_in(&cjin_repo::FileStates(repo.states.clone()), world.rows, world.config, &row),
            Some(row.hash.clone()));
    });
}
