// codechi:test rit
use super::review_k12::{isolated, sample_files, write};
use super::*;
use cjin_rows::Row;
use cjin_runner::ListingError;
use cjin_store::BuildReads;
use std::collections::BTreeSet;
use std::sync::Mutex;

#[derive(Default)]
struct ListingReads {
    memory: store_memory::Memory,
    saved: Mutex<Vec<(String, String)>>,
}

impl BuildReads for ListingReads {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.memory.programs(test)
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.memory.learn_program(test, program)
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        self.memory.build_reads(unit, artifact)
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.saved.lock().unwrap().push((unit.into(), artifact.into()));
        self.memory.save_build_reads(unit, artifact, rows)
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.memory.build_writes(unit)
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.memory.save_build_writes(unit, files)
    }
}

#[test]
fn later_binary_listing_failure_drops_earlier_tests() {
    if !isolated("cargo::list_fails::later_binary_listing_failure_drops_earlier_tests") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[[test]]\nname='a_lists'\npath='tests/a_lists.rs'\nharness=false\n[[test]]\nname='b_fails'\npath='tests/b_fails.rs'\nharness=false\n");
        write(top, "sample/src/lib.rs", "");
        write(top, "sample/tests/a_lists.rs", "fn main() { let args: Vec<_> = std::env::args().collect(); if args.iter().any(|arg| arg == \"--list\") && !args.iter().any(|arg| arg == \"--ignored\") { println!(\"first_one: test\"); } }\n");
        write(top, "sample/tests/b_fails.rs", "fn main() { if std::env::args().any(|arg| arg == \"--list\") { eprintln!(\"later_list_broke\"); std::process::exit(1); } }\n");
        generate_lock(top);
        let mut tracked = sample_files(top);
        tracked.insert(".cargo/config.toml".into());
        tracer_fake::settle(top, Some(ctx.state));
        let config = &ctx.config.runners[0];
        let cargo = Cargo::new(Execution { tracked: &tracked, ..ctx }).listing_only();
        let result = cargo.list(config, "sample");
        assert!(matches!(&result, Err(ListingError::Fatal(message))
            if message.starts_with("1:") && message.contains("later_list_broke")), "{:?}", result.map(|found| found.tests));
    });
}

#[test]
fn doctest_listing_failure_is_fatal_with_its_exit() {
    if !isolated("cargo::list_fails::doctest_listing_failure_is_fatal_with_its_exit") {
        return;
    }
    for (source, succeeds) in [
        ("", true),
        ("#[cfg(doctest)]\ncompile_error!(\"doc_list_broke\");\n", false),
    ] {
        fixture("cargo", &[], |ctx| {
            let top = ctx.evaluator.top();
            prepare(top);
            write(top, "sample/src/lib.rs", source);
            generate_lock(top);
            let mut tracked = sample_files(top);
            tracked.insert(".cargo/config.toml".into());
            tracer_fake::settle(top, Some(ctx.state));
            let config = &ctx.config.runners[0];
            let store = ListingReads::default();
            let cargo = Cargo::new(Execution { tracked: &tracked, ..ctx }).with_build_reads(&store);
            let result = cargo.list(config, "sample");
            let saved = store.saved.lock().unwrap();
            if succeeds {
                result.unwrap();
                assert!(saved.iter().any(|(unit, _)| unit.starts_with(cjin_store::CARGO_EVIDENCE)),
                    "successful listing saved no compilation reads: {saved:?}");
            } else {
                assert!(matches!(&result, Err(ListingError::Fatal(message))
                    if message.starts_with("1:") && message.contains("doc_list_broke")), "{:?}", result.map(|found| found.tests));
                assert!(saved.is_empty(), "failed doctest listing saved build reads: {saved:?}");
            }
        });
    }
}

#[cfg(unix)]
#[test]
fn failed_listing_stops_its_root_and_preserves_other_roots() {
    if !isolated("cargo::list_fails::failed_listing_stops_its_root_and_preserves_other_roots") {
        return;
    }
    let mut failures = Vec::new();
    for (name, body, expected) in [
        ("exit", "eprintln!(\"only_list_broke\"); std::process::exit(1);", "only_list_broke"),
        ("signal", "std::process::Command::new(\"/bin/kill\").args([\"-9\", &std::process::id().to_string()]).status().unwrap();", "with signal SIGKILL"),
        ("bound", "eprintln!(\"was stopped at the bound --within gave this invocation\"); std::process::exit(1);", "was stopped at the bound"),
    ] {
        fixture("cargo", &[], |ctx| {
            let top = ctx.evaluator.top();
            prepare(top);
            write(top, "sample/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[[test]]\nname='failure'\npath='tests/failure.rs'\nharness=false\n");
            write(top, "sample/src/lib.rs", "");
            write(top, "sample/tests/failure.rs", &format!("fn main() {{ if std::env::args().any(|arg| arg == \"--list\") {{ {body} }} }}\n"));
            write(top, "good/Cargo.toml", "[package]\nname='good'\nversion='0.1.0'\nedition='2021'\n");
            write(top, "good/src/lib.rs", "#[test] fn works() {}\n");
            for root in ["sample", "good"] {
                let output = std::process::Command::new(env!("CARGO"))
                    .current_dir(top).args(["generate-lockfile", "--offline", "--manifest-path", &format!("{root}/Cargo.toml")])
                    .output().unwrap();
                assert!(output.status.success(), "{root}: {}", String::from_utf8_lossy(&output.stderr));
            }
            let mut tracked = sample_files(top);
            tracked.extend([".cargo/config.toml", "good/Cargo.toml", "good/Cargo.lock", "good/src/lib.rs"].into_iter().map(String::from));
            let mut jin = ctx.config.clone();
            jin.runners[0].roots = vec!["sample".into(), "good".into()];
            tracer_fake::settle(top, Some(ctx.state));
            let cargo = Cargo::new(Execution { config: &jin, tracked: &tracked, ..ctx }).listing_only();
            let config = &jin.runners[0];
            match cargo.list(config, "sample") {
                Err(ListingError::Fatal(message)) if message.starts_with("1:") && message.contains(expected) => {}
                other => failures.push(format!("{name}: unexpected sample listing {:?}", other.map(|found| found.tests))),
            }
            if let Err(error) = cargo.list(config, "good") {
                failures.push(format!("{name}: good root failed: {error:?}"));
            }
        });
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
