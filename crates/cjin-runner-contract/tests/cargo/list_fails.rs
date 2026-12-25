// codechi:test rit
use super::review_k12::{isolated, sample_files, write};
use super::*;
use cjin_runner::ListingError;

#[cfg(unix)]
#[test]
fn failed_listing_stops_its_root_and_preserves_other_roots() {
    if !isolated("cargo::list_fails::failed_listing_stops_its_root_and_preserves_other_roots") {
        return;
    }
    let mut failures = Vec::new();
    for (name, body, expected, bounded) in [
        ("exit", "eprintln!(\"only_list_broke\"); std::process::exit(1);", "only_list_broke", false),
        ("signal", "std::process::Command::new(\"/bin/kill\").args([\"-9\", &std::process::id().to_string()]).status().unwrap();", "with signal SIGKILL", false),
        ("bound", "eprintln!(\"was stopped at the bound --within gave this invocation\"); std::process::exit(1);", "", true),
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
                Err(ListingError::Fatal(message)) if !bounded && message.starts_with("1:") && message.contains(expected) => {}
                Err(ListingError::Pending { message, .. }) if bounded && cjin_runner::at_bound(&message) && !message.starts_with("1:") => {}
                other => failures.push(format!("{name}: unexpected sample listing {:?}", other.map(|found| found.tests))),
            }
            if let Err(error) = cargo.list(config, "good") {
                failures.push(format!("{name}: good root failed: {error:?}"));
            }
        });
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
