// codechi:test zit
use super::review_k12::isolated;
use super::*;
use cjin_rows::Row;
use cjin_runner::{ListingError, RunFault, Runner};
use cjin_store::{BuildReads, ReadOnlyRefusal};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct Counting {
    memory: store_memory::Memory,
    writes: AtomicUsize,
    refuse: bool,
}

impl Counting {
    fn write(&self, call: &str) -> Result<(), String> {
        self.writes.fetch_add(1, Ordering::Relaxed);
        if self.refuse { Err(ReadOnlyRefusal::new(call).to_string()) } else { Ok(()) }
    }
}

impl BuildReads for Counting {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.memory.programs(test)
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.write("learn_program")?;
        self.memory.learn_program(test, program)
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        self.memory.build_reads(unit, artifact)
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.write("save_build_reads")?;
        self.memory.save_build_reads(unit, artifact, rows)
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.memory.build_writes(unit)
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.write("save_build_writes")?;
        self.memory.save_build_writes(unit, files)
    }
}

#[test]
fn counting_passes_build_reads_contract_in_write_and_read_only_modes() {
    cjin_store_contract::build_reads_suite(Counting::default);
    let counting = Counting { refuse: true, ..Counting::default() };
    let saved = vec!["target/output".to_string()];
    counting.memory.save_build_writes("unit", &saved).unwrap();
    cjin_store_contract::build_reads_read_only_suite(&counting, "unit", &saved);
}

#[test]
fn read_only() {
    if !isolated("cargo::read_only::read_only") {
        return;
    }
    let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs"];
    for (case, read_only) in [("write-open", false), ("read-only", true)] {
        fixture("cargo", &tracked, |ctx| {
            prepare(ctx.evaluator.top());
            generate_lock(ctx.evaluator.top());
            tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
            let config = &ctx.config.runners[0];
            let counting = Counting::default();
            let cargo = Cargo::new(ctx).with_build_reads(&counting);
            let cargo = if read_only { cargo.read_only() } else { cargo };
            cargo.prebuild_cargo(&["sample".into()]);
            let paths = if read_only {
                let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                    .arg("--list").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
                let dead = child.id();
                child.wait().unwrap();
                ["cargo-work", "staged"].map(|place| {
                    let path = ctx.state.join(place).join(format!(".old-abcd1234-{dead}-1"));
                    std::fs::create_dir_all(&path).unwrap();
                    path
                }).to_vec()
            } else { Vec::new() };
            let listing = cargo.list(config, "sample");
            if read_only {
                assert_eq!(counting.writes.load(Ordering::Relaxed), 0, "{case}");
                let Err(ListingError::Pending { message, tracer_reason: None, faults, stop: None, unkept: None, .. }) = listing else {
                    panic!("expected a pending build refusal");
                };
                assert!(faults.is_empty());
                assert!(message.contains("sample"));
                assert!(cjin_cases::ToolFault::from_text(&message).is_none());
                let cargo_work = std::fs::read_dir(ctx.state.join("cargo-work")).unwrap()
                    .map(|entry| entry.unwrap().path()).collect::<Vec<_>>();
                assert_eq!(cargo_work, vec![paths[0].clone()]);
                let lines = cjin_runner::take_removal_lines();
                for path in &paths {
                    assert!(path.is_dir(), "{case}: {}", path.display());
                    assert!(!lines.iter().any(|line| line.contains(&path.to_string_lossy().to_string())), "{case}: {lines:?}");
                }
                assert!(!ctx.evaluator.top().join("target").exists());
                return;
            }
            let found = listing.unwrap_or_else(|e| panic!("{case}: {e:?}"));
            assert!(found.tests.iter().any(|id| id == ID), "{case}: {:?}", found.tests);
            let run = cargo.run(&TestCase::parse(ID, config).unwrap()).unwrap();
            assert_passed(&run);
            assert!(run.untracked.is_empty(), "{case}: {:?}", run.untracked);
            assert!(counting.writes.load(Ordering::Relaxed) > 0, "{case}");
        });
    }
}

#[test]
fn refused_write() {
    if !isolated("cargo::read_only::refused_write") {
        return;
    }
    fixture("cargo", &[".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs"], |ctx| {
        prepare(ctx.evaluator.top());
        generate_lock(ctx.evaluator.top());
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let store = Counting { refuse: true, ..Counting::default() };
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(&ctx.config.runners[0], "sample").unwrap_or_else(|e| panic!("refused listing: {e:?}"));
        assert!(found.tests.iter().any(|id| id == ID), "{:?}", found.tests);
        assert_eq!(store.writes.load(Ordering::Relaxed), 1);
        let faults = cargo.faults_left();
        assert_eq!(faults.len(), 1);
        assert_eq!(faults[0].fault.reason, "internal");
        assert!(faults[0].cause.starts_with("a write reached a store Jin opened read-only and the store refused it ("));
        assert!(ctx.permit.shut_at().is_some());
    });
}

#[test]
fn read_only_listing_faults() {
    if !isolated("cargo::read_only::read_only_listing_faults") {
        return;
    }
    let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs"];
    for (case, manifest, reason, token) in [
        ("stale-lock", Some("[package]\nname='sample'\nversion='0.2.0'\nedition='2021'\n"), Some("lock-stale"), "sample"),
        ("invalid-manifest", Some("[package\n"), None, "Cargo.toml"),
        ("needs-build", None, None, "sample"),
    ] {
        fixture("cargo", &tracked, |ctx| {
            let top = ctx.evaluator.top();
            prepare(top);
            generate_lock(top);
            if let Some(manifest) = manifest {
                fs::write(top.join("sample/Cargo.toml"), manifest).unwrap();
            }
            tracer_fake::settle(top, Some(ctx.state));
            let listing = Cargo::new(ctx).read_only().list(&ctx.config.runners[0], "sample");
            match (listing, reason) {
                (Err(ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. }), Some(reason)) => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    assert_eq!(met.fault.reason, reason, "{case}: {message}");
                    assert_eq!(message, met.cause);
                    assert!(met.cause.contains(token), "{case}: {message}");
                }
                (Err(ListingError::Pending { message, tracer_reason: None, faults, stop: None, unkept: None, .. }), None) if faults.is_empty() => {
                    assert!(message.contains(token), "{case}: {message}");
                    if case == "invalid-manifest" {
                        assert!(message.contains("unclosed table"), "{case}: {message}");
                    }
                    assert!(message.contains("Next: cjin prove"), "{case}: {message}");
                    assert!(cjin_cases::ToolFault::from_text(&message).is_none(), "{case}: {message}");
                }
                (Err(error), _) => panic!("{case}: unexpected listing error: {error:?}"),
                (Ok(_), _) => panic!("{case}: expected a listing error"),
            }
        });
    }
}

#[test]
fn broken_manifest_is_a_failed_listing() {
    if !isolated("cargo::read_only::broken_manifest_is_a_failed_listing") {
        return;
    }
    let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs", "broken/Cargo.toml"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        generate_lock(top);
        fs::create_dir_all(top.join("broken")).unwrap();
        fs::write(top.join("broken/Cargo.toml"), "[package\n").unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let mut jin = ctx.config.clone();
        jin.runners[0].roots.push("broken".into());
        let config = jin.runners[0].clone();
        let cargo = Cargo::new(Execution { config: &jin, ..ctx });
        let listing = cargo.list(&config, "broken");
        let Err(ListingError::Fatal(text)) = listing else {
            panic!("expected a failed listing for broken: {:?}", listing.err());
        };
        assert!(text.starts_with("1:"), "{text}");
        assert!(text.contains("Cargo.toml"), "{text}");
        assert!(text.contains("unclosed table"), "{text}");
        assert!(cjin_cases::ToolFault::from_text(&text).is_none(), "{text}");
        let found = cargo.list(&config, "sample").unwrap_or_else(|error| panic!("sample: {error:?}"));
        assert!(found.tests.iter().any(|id| id == ID), "{:?}", found.tests);
    });
}

#[test]
fn metadata_leaves_lock_absent() {
    if !isolated("cargo::read_only::metadata_leaves_lock_absent") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        generate_lock(top);
        std::fs::rename(top.join("sample"), top.join("locked")).unwrap();
        prepare(top);
        tracer_fake::settle(top, Some(ctx.state));
        let lock = top.join("sample").join("Cargo.lock");
        let mut jin = ctx.config.clone();
        jin.runners[0].roots.push("locked".into());
        let config = jin.runners[0].clone();
        let cargo = Cargo::new(Execution { config: &jin, ..ctx }).read_only();
        let result = cargo.workspace_meta("sample");
        let Err(cjin_runner::StepFault::Run(RunFault::Failed(err))) = result else { panic!("{result:?}") };
        assert!(err.contains(&lock.to_string_lossy().to_string()), "{err}");
        assert!(cjin_cases::ToolFault::from_text(&err).is_none(), "{err}");
        assert!(!lock.exists());

        for (root, missing_lock) in [("sample", true), ("locked", false)] {
            let listing = cargo.list(&config, root);
            let Err(ListingError::Pending { message, tracer_reason: None, faults, stop: None, unkept: None, .. }) = listing else {
                panic!("expected a pending listing for {root}");
            };
            assert!(faults.is_empty());
            assert!(message.contains("Next: cjin prove"), "{root}: {message}");
            assert!(cjin_cases::ToolFault::from_text(&message).is_none(), "{root}: {message}");
            if missing_lock {
                assert!(message.contains(&lock.to_string_lossy().to_string()), "{message}");
                assert!(message.contains("no Cargo.lock"), "{message}");
            } else {
                assert!(message.contains(root), "{message}");
                assert!(message.contains("build"), "{message}");
                assert!(!message.contains("no Cargo.lock"), "{message}");
            }
        }
        assert!(!lock.exists());
        assert!(top.join("locked/Cargo.lock").is_file());
    });
}

#[test]
fn read_only_places_without_cargo() {
    if !isolated("cargo::read_only::read_only_places_without_cargo") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        std::fs::write(top.join("sample/Cargo.toml"), "invalid = [").unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let read_only = Cargo::new(ctx).read_only();
        let place = read_only.file_of(&case).unwrap();
        assert!(place.starts_with("sample/") && place.ends_with('/'), "{place}");
        assert_eq!(read_only.stored_file_of(&case).unwrap(), None);
        assert!(Cargo::new(ctx).file_of(&case).is_err());
    });
}
