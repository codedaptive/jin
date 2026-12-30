// codechi:test zit
use crate::{MissingStore, Refused};
use cjin_rows::{Row, ABSENT, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn refuse_fatal_rows() {
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let bounded = "10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let fault = "tool fault: tool-missing; slower path: install it";
    let rows = [
        ("unnamed 3:", format!("3:{diagnosis}")),
        ("plain", diagnosis.clone()),
        ("unnamed 4:", format!("4:{diagnosis}")),
        ("build", format!("1:{diagnosis}")),
        ("build_gone", format!("1:{diagnosis}")),
        ("per-file root chain", "1:build failed".into()),
        ("per-folder root chain", "1:build failed".into()),
        ("nested root reads only its own", "1:build failed".into()),
        ("configured nested root", "1:build failed".into()),
        ("other file's test named", "1:build failed".into()),
        ("fault", format!("4:{diagnosis}\n{fault}")),
    ];
    let mut failures = Vec::new();
    for (name, error) in rows {
        let db = Memory::default();
        let (runner, root, inventory) = match name {
            "build_gone" => ("r", "p", Some(("r:p", "p/a.py", "r:p/t.py::t", "p/t.py"))),
            "per-file root chain" => ("py", "a/x.py", Some(("py:a", "a/src.py", "py:a/x.py::test_x", "a/x.py"))),
            "per-folder root chain" => ("py", "a/sub", Some(("py:a", "a/src.py", "py:a/sub/t.py::test_x", "a/sub/t.py"))),
            "nested root reads only its own" => ("py", "a/sub/x.py", Some(("py:a", "a/src.py", "py:a/sub/x.py::test_x", "a/sub/x.py"))),
            "configured nested root" => ("py", "a/sub/x.py", Some(("py:a/sub", "a/src.py", "py:a/sub/x.py::test_x", "a/sub/x.py"))),
            "other file's test named" => ("py", "a/x.py", Some(("py:a", "a/src.py", "py:a/y.py::test_y", "a/y.py"))),
            _ => ("py", "a", None),
        };
        if let Some((folder, path, test, file)) = inventory {
            let rows = [Row::new(WT, path, "old")];
            db.save_inventory_needing(folder, "k", &rows, &[test.into()], &[], None, &[(test.into(), file.into())]).unwrap();
            db.save_run(&SavedRun {
                test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
                output: "", caller: "test", group: None, reason: None,
            }, &[]).unwrap();
        }
        let mut refused = Refused::default();
        let config = cjin_cases::RunnerConfig {
            name: runner.into(), kind: "pytest".into(), program: None,
            roots: match name {
                "nested root reads only its own" | "configured nested root" => vec!["a".into(), "a/sub".into()],
                "build_gone" => vec!["p".into()],
                _ => vec!["a".into()],
            },
        };
        let walk = if name == "configured nested root" {
            cjin_cases::RunnerConfig { roots: vec![root.into()], ..config.clone() }
        } else {
            config.clone()
        };
        if let Err(error) = refused.refuse_fatal(&walk, &config, root, error, None, &MissingStore::new(&db), &|_| ABSENT.into()) {
            failures.push(format!("{name}: returned error {error}"));
            continue;
        }
        let checks = match name {
            "unnamed 3:" | "plain" | "unnamed 4:" => vec![
                ("messages", refused.messages == [format!("py:a: {bounded}")]),
                ("whole", refused.whole == [format!("py:a: {diagnosis}")]),
                ("fatal", refused.fatal == Some(format!("1:{bounded}"))),
                ("faulted", refused.faulted.is_empty()),
            ],
            "build" => vec![
                ("messages", refused.messages == [format!("py:a: 1:{bounded}")]),
                ("whole", refused.whole == [format!("py:a: {diagnosis}")]),
                ("listing_why", refused.listing_why("py:a") == format!("py:a: {diagnosis}")),
                ("fatal", refused.fatal == Some(format!("1:{bounded}"))),
            ],
            "build_gone" => vec![
                ("fatal", refused.fatal == Some(format!(
                    "1:11 earlier lines (126 bytes) not shown\n{}", bounded.split_once('\n').unwrap().1
                ))),
            ],
            "per-file root chain" => vec![("fatal", refused.fatal.as_deref() == Some(
                "1:py:a/x.py::test_x tests a/src.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed"
            ))],
            "per-folder root chain" => vec![("fatal", refused.fatal.as_deref() == Some(
                "1:py:a/sub/t.py::test_x tests a/src.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed"
            ))],
            "nested root reads only its own" => vec![
                ("fatal", refused.fatal.as_deref() == Some("1:build failed")),
            ],
            "configured nested root" => vec![("fatal", refused.fatal.as_deref() == Some(
                "1:py:a/sub/x.py::test_x tests a/src.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed"
            ))],
            "other file's test named" => vec![("fatal", refused.fatal.as_deref() == Some(
                "1:py:a/y.py::test_y tests a/src.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed"
            ))],
            "fault" => vec![
                ("faulted", refused.faulted == [("py:a".into(), format!("{bounded}\n{fault}"))]),
                ("messages", refused.messages.is_empty()),
            ],
            _ => unreachable!(),
        };
        for (field, passed) in checks {
            if !passed {
                failures.push(format!("{name}: {field} did not match; refused={refused:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
