// codechi:test zit
use super::review_k12::isolated;
use super::*;
use cjin_rows::Row;
use cjin_runner::ListingError;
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

    fn build_writes(&self, unit: &str) -> Result<Vec<String>, String> {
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
            let listing = cargo.list(config, "sample");
            if read_only {
                assert_eq!(counting.writes.load(Ordering::Relaxed), 0, "{case}");
                let Err(ListingError::Fatal(text)) = listing else { panic!("expected a fatal build refusal") };
                assert_eq!(cjin_cases::ToolFault::from_text(&text).unwrap().reason, "internal");
                assert!(text.contains("sample"));
                assert!(!ctx.state.join("cargo-work").exists());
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
        assert!(matches!(cargo.list(&ctx.config.runners[0], "sample"),
            Err(ListingError::Fatal(text)) if text == ReadOnlyRefusal::new("save_build_reads").to_string()));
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
        tracer_fake::settle(top, Some(ctx.state));
        let result = Cargo::new(ctx).read_only().workspace_meta("sample");
        assert!(!top.join("sample/Cargo.lock").exists());
        assert!(result.unwrap_err().contains("--locked"));
    });
}
