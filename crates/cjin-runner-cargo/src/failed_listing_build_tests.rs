// codechi:test zut
use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave};
use cjin_runner::{ListingError, MetFault, StepFault};
use cjin_store::BuildReads;
use std::time::{Instant, SystemTime};

#[test]
fn failed_listing_build_names_the_root_not_listed_when_a_file_changed() {
    with_reads(Ok(None), |cargo| {
        let since = Instant::now();
        let failure = StepFault::Tool(MetFault::new("cargo", "cargo build", "failed", "tool-failed", since));
        cargo.build_changes.lock().unwrap().insert("r".into(), (failure.clone(), "src/lib.rs".into()));
        assert_eq!(cargo.failed_listing_build("r", SystemTime::now(), since, failure), ListingError::Pending {
            message: "src/lib.rs changed while r's listing was built; r is not listed, and how many tests are left is not yet known.".into(),
            unkept: Some(cjin_runner::Unkept::Changed("src/lib.rs".into())), tests: Vec::new(), stop: None, faults: vec![], tracer_reason: None,
        });
    });
}

struct ListingRows {
    untracked: bool,
    edited: bool,
    listing_evidence: std::sync::Mutex<Option<cjin_rows::RunEvidence>>,
    empty: bool,
}

impl cjin_rows::RowSource for ListingRows {
    fn top(&self) -> &std::path::Path { std::path::Path::new("/repo") }
    fn private(&self, _: &std::path::Path) -> bool { false }
    fn declared_outside(&self, _: &std::path::Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> cjin_rows::Row { cjin_rows::Row::new(kind, name, "hash") }
    fn current(&self, row: &cjin_rows::Row) -> String { row.hash.clone() }
    fn list_rows(&self, root: &str) -> Vec<cjin_rows::Row> {
        assert_eq!(root, "r");
        vec![cjin_rows::Row::new("list", "r", "list-hash")]
    }
    fn rows_from_reads(
        &self, reads: &std::collections::BTreeSet<std::path::PathBuf>,
        kinds: &std::collections::BTreeMap<std::path::PathBuf, &'static str>,
        _: &std::collections::BTreeSet<std::path::PathBuf>, tracked: &std::collections::BTreeSet<String>, created: &std::collections::BTreeSet<std::path::PathBuf>,
    ) -> cjin_rows::ReadRows {
        assert_eq!(reads, &std::collections::BTreeSet::from([std::path::PathBuf::from("/repo/src/lib.rs")]));
        assert_eq!(kinds, &std::collections::BTreeMap::from([(std::path::PathBuf::from("/repo/src/lib.rs"), "wt")]));
        assert_eq!(tracked, &std::collections::BTreeSet::from([String::from("src/lib.rs")]));
        assert_eq!(created, &std::collections::BTreeSet::from([std::path::PathBuf::from("/repo/target/generated")]));
        cjin_rows::ReadRows {
            rows: if self.empty { vec![] } else { vec![cjin_rows::Row::new("wt", "src/lib.rs", "read-hash")] },
            untracked: if self.untracked { vec!["untracked.txt".into(), "other.txt".into(), "untracked.txt".into()] } else { vec![] },
            outputs: Default::default(),
        }
    }
    fn changed_since(&self, rows: &[cjin_rows::Row], started: SystemTime, evidence: Option<&cjin_rows::RunEvidence>) -> Option<String> {
        if rows.iter().any(|row| row.kind == "list") {
            *self.listing_evidence.lock().unwrap() = evidence.cloned();
        }
        if self.edited && started == SystemTime::UNIX_EPOCH && rows.iter().any(|row| row.name == "src/lib.rs") {
            Some("src/lib.rs".into())
        } else {
            None
        }
    }
}

fn failed_listing_case(case: &str) {
    use cjin_runner::RunFault;
    let since = Instant::now();
    let failed = StepFault::Run(RunFault::Failed("1:build failed".into()));
    let failure = match case {
        "deadline" => StepFault::Tool(MetFault::new("cargo", "cargo build", "deadline", "listing-timeout", since)),
        "no_status" => StepFault::Tool(MetFault { met: since, fault: cjin_cases::ToolFault::internal(), cause: "no status".into() }),
        _ => failed.clone(),
    };
    let source = ListingRows {
        untracked: case == "untracked", edited: case == "edited",
        empty: matches!(case, "no_reads" | "no_reads_read_only"), listing_evidence: Default::default(),
    };
    let config = cjin_cases::JinConfig::default();
    let tracked = ["src/lib.rs".into()].into();
    let tracer = tracer_fake::Fake::new([]);
    let ctx = cjin_execution::Execution {
        config: &config, tracked: &tracked, evaluator: &source, state: std::path::Path::new("/repo/state"),
        tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let mem = store_memory::Memory::default();
    let cargo = crate::Cargo::new(ctx).with_build_reads(&mem);
    let cargo = if case == "no_reads_read_only" { cargo.read_only() } else { cargo };
    ListingBuild {
        reads: vec![ReadSave::Kept { unit: "u".into(), artifact: "a".into(), rows: vec![] }],
        ..Default::default()
    }.stage(&cargo, &mem, (&["r".into()], true), None);
    let evidence = cjin_rows::RunEvidence {
        created: ["/repo/target/generated".into()].into(),
        removed: ["/repo/r/tmp".into()].into(), ..Default::default()
    };
    cargo.failed_reads.lock().unwrap().insert("r".into(), crate::failed_reads::FailedReads {
        fault: if case == "different_fault" { StepFault::Run(RunFault::Failed("1:other".into())) } else { failure.clone() },
        started: SystemTime::UNIX_EPOCH,
        reads: ["/repo/src/lib.rs".into()].into(),
        kinds: [("/repo/src/lib.rs".into(), "wt")].into(),
        evidence: evidence.clone(),
        unresolved: Default::default(),
    });
    let result = cargo.failed_listing_build("r", SystemTime::now(), since, failure.clone());
    let result = if case == "second_failure" {
        assert_eq!(result, ListingError::Failed {
            message: "1:build failed".into(),
            reads: vec![cjin_rows::Row::new("wt", "src/lib.rs", "read-hash"), cjin_rows::Row::new("list", "r", "list-hash")],
        });
        cargo.failed_listing_build("r", SystemTime::now(), since, failure.clone())
    } else { result };
    let expected = match case {
        "deadline" | "no_status" | "different_fault" | "second_failure" => None,
        _ => Some(evidence),
    };
    assert_eq!(*source.listing_evidence.lock().unwrap(), expected, "{case}");
    cargo.settle_listing("r", &Err(result.clone()));
    match case {
        "tracked" => assert_eq!(result, ListingError::Failed {
            message: "1:build failed".into(),
            reads: vec![cjin_rows::Row::new("wt", "src/lib.rs", "read-hash"), cjin_rows::Row::new("list", "r", "list-hash")],
        }),
        "untracked" => match result {
            ListingError::Fatal(message) => {
                assert!(message.starts_with("1:build failed\n"), "{message}");
                assert_eq!(message.matches("untracked.txt").count(), 1, "{message}");
                assert_eq!(message.matches("other.txt").count(), 1, "{message}");
            }
            other => panic!("{case}: {other:?}"),
        },
        "edited" => assert_eq!(result, ListingError::Pending {
            message: "src/lib.rs changed while r's listing was built; r is not listed, and how many tests are left is not yet known.".into(),
            unkept: Some(cjin_runner::Unkept::Changed("src/lib.rs".into())), stop: None, faults: vec![], tracer_reason: None, tests: Vec::new(),
        }),
        "deadline" | "no_status" => match result {
            ListingError::Pending { faults, tests, .. } => {
                let [met]: [_; 1] = faults.try_into().unwrap();
                assert_eq!(StepFault::Tool(met), failure);
                assert!(tests.is_empty());
            }
            other => panic!("{case}: {other:?}"),
        },
        "different_fault" | "second_failure" | "no_reads" => assert_eq!(result, ListingError::Fatal("1:build failed".into())),
        "no_reads_read_only" => assert_eq!(result, ListingError::Pending {
            message: "build failed\nNext: cjin prove.".into(),
            unkept: None, stop: None, faults: vec![], tracer_reason: None, tests: Vec::new(),
        }),
        _ => unreachable!(),
    }
    match case {
        "tracked" => {
            assert!(cargo.store.build_reads(&mem, "u", "a").is_some());
            assert!(mem.build_reads("u", "a").unwrap().is_some());
        }
        "untracked" | "no_reads" | "no_reads_read_only" | "different_fault" | "second_failure" => {
            assert!(cargo.store.build_reads(&mem, "u", "a").is_none());
            assert!(mem.build_reads("u", "a").unwrap().is_none());
        }
        _ => {}
    }
}

macro_rules! failed_listing_rows {
    ($($name:ident => $case:literal),+ $(,)?) => {$ (
        #[test]
        fn $name() { failed_listing_case($case); }
    )+};
}
failed_listing_rows! {
    tracked_reads => "tracked",
    untracked_read => "untracked",
    no_reads_is_fatal_and_not_kept => "no_reads",
    no_reads_read_only_is_pending_and_not_kept => "no_reads_read_only",
    edited_read => "edited",
    deadline_with_saved_reads => "deadline",
    no_exit_code_with_saved_reads => "no_status",
    different_fault => "different_fault",
    second_failure_after_reads_taken => "second_failure",
}
