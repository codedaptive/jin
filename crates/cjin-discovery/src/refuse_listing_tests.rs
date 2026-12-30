// codechi:test zit
use crate::{FailedInventory, MissingStore, Refused};
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, ABSENT, WT};
use cjin_runner::{ListingError, Unkept};
use cjin_store::{Inventories, Observations, SavedRun};
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn refuse_listing_keeps_a_failed_listing() {
    let fault = cjin_cases::ToolFault::internal().error("x");
    assert!(cjin_cases::ToolFault::from_text(&fault).is_some());
    let reads = vec![Row::new(WT, "a/x.py", "1")];
    let mut failures = Vec::new();
    for (name, kind, message, rows, kept) in [
        ("py", "pytest", "1:collection failed", reads.clone(), true),
        ("rs", "cargo", "1:collection failed", reads.clone(), true),
        ("py", "pytest", "1:collection failed", vec![], false),
        ("swift", "swift", "1:collection failed", reads.clone(), false),
        ("py", "pytest", fault.as_str(), reads.clone(), false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let db = Memory::default();
            let config = RunnerConfig { name: name.into(), kind: kind.into(), roots: vec!["a".into()], program: None };
            let mut refused = Refused::default();
            refused.refuse_listing(
                ListingError::Failed { message: message.into(), reads: rows.clone() },
                &config, &config, "a", &Fake::default(), &MissingStore::new(&db), &|_| "1".into(), &|_| false,
            ).unwrap();
            let source = format!("{name}:a");
            assert!(refused.failed.contains(&source));
            assert_eq!(refused.failed_inventories, if kept {
                vec![FailedInventory { source: format!("{name}:a"), key: cjin_rows::registration_key(&rows),
                    rows: rows.clone(), failure: "1:collection failed".into() }]
            } else { vec![] });
            let inventories = db.inventories_of(&source).unwrap();
            assert_eq!(inventories.len(), usize::from(kept));
            if kept {
                let inventory = &inventories[0];
                assert_eq!(inventory.failure.as_deref(), Some("1:collection failed"));
                assert_eq!(inventory.rows, rows);
                assert_eq!(inventory.key, cjin_rows::registration_key(&rows));
                assert!(inventory.tests.is_empty());
                assert!(inventory.ignored.is_empty());
            }
        });
        if result.is_err() {
            failures.push(format!("{name}/{kind}, {message}, {} reads", rows.len()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn refuse_listing_rows() {
    let config = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let met = std::time::Instant::now();
    let fault = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", met);
    let later = cjin_runner::MetFault::new("pytest", "run", "wait failed", "wait-error", met + std::time::Duration::from_millis(1));
    let tracer = cjin_runner::MetFault::new("tracer", "start", "not installed", "tool-missing", met);
    let (temp_fault, temp_cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"),
    );
    let temp = cjin_runner::MetFault { fault: temp_fault, cause: temp_cause, met: met + std::time::Duration::from_millis(1) };
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let bounded = "10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let rows = [
        ("fatal", ListingError::Fatal(diagnosis.clone())),
        ("failed", ListingError::Failed { message: diagnosis.clone(), reads: vec![Row::new(WT, "a/x.py", "1")] }),
        ("pending finding", ListingError::Pending { faults: vec![], stop: None,
            message: format!("1:{diagnosis}"), tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()],
            unkept: None,
        }),
        ("pending message", ListingError::Pending { faults: vec![fault.clone()], stop: None,
            message: diagnosis.clone(), tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()],
            unkept: None,
        }),
        ("ordered faults", ListingError::Pending { faults: vec![fault.clone(), later.clone()], stop: None,
            message: diagnosis.clone(), tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()], unkept: None,
        }),
        ("tracer fault", ListingError::Pending {
            faults: vec![tracer.clone()], stop: None, message: diagnosis.clone(), tracer_reason: Some(tracer.cause.clone()), tests: vec![],
            unkept: None,
        }),
        ("inputs unknown", ListingError::Pending {
            faults: vec![], stop: None, message: "inputs unknown".into(), tracer_reason: Some("inputs unknown".into()),
            tests: vec![], unkept: None,
        }),
        ("picked gone", ListingError::Pending { faults: vec![], stop: None, message: diagnosis.clone(), tracer_reason: None, tests: vec![], unkept: None }),
        ("per-file pending names root chain", ListingError::Pending { faults: vec![], stop: None, message: diagnosis.clone(), tracer_reason: None, tests: vec![], unkept: None }),
        ("per-file pending names other file's test", ListingError::Pending { faults: vec![], stop: None, message: diagnosis.clone(), tracer_reason: None, tests: vec![], unkept: None }),
        ("configured nested root", ListingError::Pending { faults: vec![], stop: None, message: "collection failed".into(), tracer_reason: None, tests: vec![], unkept: None }),
        ("not kept late", ListingError::Pending { faults: vec![], stop: None, unkept: Some(Unkept::LateReports),
            message: "listing reports arrived late; tests left: py:a/test_one.py::test_one (1).\na second line".into(),
            tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()] }),
        ("not kept", ListingError::Pending { faults: vec![fault.clone()], stop: None, unkept: Some(Unkept::Changed("a/x.py".into())),
            message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).\na second line".into(),
            tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()] }),
        ("not kept mixed faults", ListingError::Pending { faults: vec![fault.clone(), temp.clone()], stop: None,
            unkept: Some(Unkept::Changed("a/x.py".into())), message: "a/x.py changed".into(),
            tracer_reason: None, tests: vec![] }),
        ("not kept untraced", ListingError::Pending { faults: vec![fault.clone()], stop: None, unkept: Some(Unkept::Changed("a/x.py".into())),
            message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).\na second line".into(),
            tracer_reason: Some("trace unavailable".into()), tests: vec!["py:a/test_one.py::test_one".into()] }),
        ("not kept untraced without a fault", ListingError::Pending { faults: vec![], stop: None, unkept: Some(Unkept::Changed("a/x.py".into())),
            message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).\na second line".into(),
            tracer_reason: Some("trace unavailable".into()), tests: vec!["py:a/test_one.py::test_one".into()] }),
    ];
    let mut failures = Vec::new();
    for (name, error) in rows {
        let db = Memory::default();
        let gone = matches!(name, "picked gone" | "per-file pending names root chain" | "per-file pending names other file's test" | "configured nested root");
        let (root, test, file) = match name {
            "configured nested root" => ("a/sub/x.py", "py:a/sub/x.py::test_x", "a/sub/x.py"),
            "per-file pending names root chain" => ("a/x.py", "py:a/x.py::test_x", "a/x.py"),
            "per-file pending names other file's test" => ("a/x.py", "py:a/y.py::test_y", "a/y.py"),
            _ => ("a", "py:a/t.py::t", "a/t.py"),
        };
        if gone {
            let rows = [Row::new(WT, "a/a.py", "old")];
            let source = if name == "configured nested root" { "py:a/sub" } else { "py:a" };
            db.save_inventory_needing(source, "k", &rows, &[test.into()], &[], None, &[(test.into(), file.into())]).unwrap();
            db.save_run(&SavedRun {
                test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
                output: "", caller: "test", group: None, reason: None,
            }, &[]).unwrap();
        }
        let configured = if name == "configured nested root" {
            RunnerConfig { roots: vec!["a".into(), "a/sub".into()], ..config.clone() }
        } else {
            config.clone()
        };
        let walk = if name == "configured nested root" {
            RunnerConfig { roots: vec![root.into()], ..configured.clone() }
        } else {
            configured.clone()
        };
        let runner = Fake { listing_error: None, ..Default::default() };
        let mut refused = Refused::default();
        let result = refused.refuse_listing(
            error, &walk, &configured, root, &runner, &MissingStore::new(&db),
            &|_| if gone { ABSENT.into() } else { "1".into() }, &|id| gone && id == test,
        );
        match result {
            Err(error) => {
                failures.push(format!("{name}: returned error {error}"));
                continue;
            }
            Ok(cases) if name.starts_with("not kept") && !cases.is_empty() => {
                failures.push(format!("{name}: returned nonempty cases {cases:?}"));
            }
            Ok(_) => {}
        }
        if !name.starts_with("not kept") && !refused.unkept.is_empty() {
            failures.push(format!("{name}: unexpected unkept {:?}", refused.unkept));
        }
        let message = format!("py:a: {bounded}");
        let whole = format!("py:a: {diagnosis}");
        let checks = match name {
            "fatal" | "failed" => vec![
                ("seen", if name == "failed" { refused.seen == ["py:a"] } else { refused.seen.is_empty() }),
                ("failed", refused.failed == ["py:a"]),
                ("messages", refused.messages == [message]),
                ("whole", refused.whole == [whole]),
            ],
            "pending finding" => vec![
                ("findings", refused.findings.is_empty()),
                ("messages", refused.messages == [message.clone()]),
                ("whole", refused.whole == [whole]),
                ("pending", refused.pending.first().is_some_and(|(_, reasons)| reasons == &[bounded])),
                ("met_faults", refused.met_faults.is_empty()),
            ],
            "pending message" => vec![
                ("messages", refused.messages == [message.clone()]),
                ("whole", refused.whole == [whole]),
                ("pending", refused.pending.first().is_some_and(|(_, reasons)| reasons == &[message])),
                ("met_faults", refused.met_faults == [fault.clone()]),
                ("failed", refused.failed == ["py:a"]),
            ],
            "ordered faults" => vec![
                ("met_faults in meeting order", refused.met_faults == [fault.clone(), later.clone()]),
                ("first fault", refused.met_faults.first() == Some(&fault)),
                ("failed", refused.failed == ["py:a"]),
            ],
            "tracer fault" => vec![
                ("messages", refused.messages == [message]),
                ("whole", refused.whole == [whole]),
                ("tracer_faulted", refused.tracer_faulted == ["py:a"]),
                ("met_faults", refused.met_faults.is_empty()),
                ("findings", refused.findings == ["tracer: start: not installed"]),
                ("failed", refused.failed.is_empty()),
            ],
            "inputs unknown" => vec![
                ("messages", refused.messages == ["py:a: inputs unknown"]),
                ("whole", refused.whole == ["py:a: inputs unknown"]),
                ("unkept", refused.unkept.is_empty()),
            ],
            "not kept mixed faults" => vec![
                ("met_faults", refused.met_faults.is_empty()),
                ("earlier fault went around", refused.went_around == [fault.clone()]),
                ("temp meeting", refused.temp_met == Some(temp.met)),
                ("temp ending", refused.faulted == [("py:a".into(), format!("{}\n{}", temp.cause, temp.fault.line()))]),
                ("failed", refused.failed == ["py:a"]),
                ("unkept", refused.unkept.is_empty()),
            ],
            "not kept" | "not kept late" | "not kept untraced" | "not kept untraced without a fault" => vec![
                ("unkept", refused.unkept == [("py:a".into(),
                    if name == "not kept late" {
                        "py:a: listing reports arrived late; tests left: py:a/test_one.py::test_one (1).".into()
                    } else {
                        "py:a: a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).".into()
                    },
                    vec![cjin_cases::TestCase::parse("py:a/test_one.py::test_one", &config).unwrap()])]),
                ("failed", refused.failed.is_empty()),
                ("pending", refused.pending.is_empty()),
                ("messages", if matches!(name, "not kept" | "not kept late") { refused.messages.is_empty() } else {
                    refused.messages == ["py:a: trace unavailable"]
                }),
                ("whole", refused.whole.is_empty()),
                ("findings", refused.findings.is_empty()),
                ("tracer_faulted", if matches!(name, "not kept" | "not kept late") { refused.tracer_faulted.is_empty() } else { refused.tracer_faulted == ["py:a"] }),
                ("fatal", refused.fatal.is_none()),
                ("met_faults", refused.met_faults.is_empty()),
                ("went_around", if matches!(name, "not kept" | "not kept untraced") { refused.went_around == [fault.clone()] } else { refused.went_around.is_empty() }),
            ],
            "picked gone" => vec![("fatal", refused.fatal == Some(format!(
                "1:11 earlier lines (127 bytes) not shown\n{}",
                bounded.strip_prefix("10 earlier lines (31 bytes) not shown\n").unwrap()
            )))],
            "per-file pending names root chain" => vec![
                ("fatal", refused.fatal == Some(format!(
                    "1:11 earlier lines (132 bytes) not shown\n{}",
                    bounded.strip_prefix("10 earlier lines (31 bytes) not shown\n").unwrap()
                ))),
                ("whole", refused.whole == [format!(
                    "py:a/x.py: py:a/x.py::test_x tests a/a.py, which no longer exists. Delete the test or point it at the new file.\n{diagnosis}"
                )]),
            ],
            "per-file pending names other file's test" => vec![("whole", refused.whole == [format!(
                "py:a/x.py: py:a/y.py::test_y tests a/a.py, which no longer exists. Delete the test or point it at the new file.\n{diagnosis}"
            )])],
            "configured nested root" => vec![
                ("fatal", refused.fatal.as_deref() == Some("1:py:a/sub/x.py::test_x tests a/a.py, which no longer exists. Delete the test or point it at the new file.\ncollection failed")),
                ("whole", refused.whole == ["py:a/sub/x.py: py:a/sub/x.py::test_x tests a/a.py, which no longer exists. Delete the test or point it at the new file.\ncollection failed"]),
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

#[test]
fn refuse_listing_unkept_beside_met_fault() {
    let config = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None };
    let met = std::time::Instant::now();
    let unkept = cjin_runner::MetFault::new("pytest", "list", "wait failed", "wait-error", met);
    let other = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", met);
    let db = Memory::default();
    let runner = Fake { listing_error: None, ..Default::default() };
    let mut refused = Refused::default();
    let calls = [
        ("a", ListingError::Pending { faults: vec![unkept.clone()], stop: None, unkept: Some(Unkept::Changed("a/x.py".into())),
            message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).".into(),
            tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()] }),
        ("b", ListingError::Pending { faults: vec![other.clone()], stop: None, unkept: None,
            message: "collect failed".into(), tracer_reason: None, tests: vec!["py:b/test_two.py::test_two".into()] }),
    ];
    for (root, error) in calls {
        refused.refuse_listing(error, &config, &config, root, &runner, &MissingStore::new(&db), &|_| "1".into(), &|_| false).unwrap();
    }
    assert_eq!(refused.met_faults, [other], "{refused:?}");
    assert_eq!(refused.went_around, [unkept], "{refused:?}");
    assert_eq!(refused.failed, ["py:b"], "{refused:?}");
}

#[test]
fn fatal_tool_keeps_listing_moment() {
    let met = std::time::Instant::now() - std::time::Duration::from_secs(42);
    let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"),
    );
    let error = ListingError::FatalTool(cjin_runner::MetFault { fault, cause, met });
    let config = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let db = Memory::default();
    let mut refused = Refused::default();
    let (_, listing) = crate::fresh_listing::fresh_listing(&mut refused, "py:a", || Err(Box::new(error))).unwrap();
    refused.refuse_listing(
        *listing.err().unwrap(), &config, &config, "a", &Fake::default(), &MissingStore::new(&db), &|_| "1".into(), &|_| false,
    ).unwrap();
    assert_eq!(refused.temp_met, Some(met));
    assert_eq!(refused.faulted, [("py:a".into(), concat!(
        "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory\n",
        "tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write",
    ).into())]);
}
