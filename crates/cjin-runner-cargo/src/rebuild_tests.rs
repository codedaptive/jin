// codechi:test zut
use super::failed_build_tests::{assert_failure, failure, Source};
use super::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_runner::ListingError;
use cjin_tracer::Traced;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::SystemTime;

enum Expected {
    Build(Option<&'static str>),
    Fault(&'static str, &'static str),
}

#[test]
fn trace_build_errors() {
    use Expected::{Build, Fault};
    let both = BTreeSet::from(["a/Cargo.toml".to_string(), "a/src/lib.rs".to_string()]);
    let manifest = BTreeSet::from(["a/Cargo.toml".to_string()]);
    for (case, tracked, visible, changed, traced, expected) in [
        ("a failed build is judged by the tracked set, a read tracked outside visible is kept", &both, &manifest, None,
            failure(), Build(None)),
        ("a failed build is judged by the tracked set, a visible untracked read stops", &manifest, &both, None, failure(),
            Build(Some("a/src/lib.rs, which git does not track"))),
        ("Cargo checks reads from the build's start", &both, &both, Some("a/src/lib.rs"), failure(),
            Build(Some("a/src/lib.rs changed during the Cargo build"))),
        ("unbounded deadline", &both, &both, None,
            Traced { over_limit: true, code: None, why: "it passed its 360 s deadline".into(), ..failure() },
            Fault("4:the Cargo build was stopped at the 360 s deadline", "360 s deadline")),
        ("cannot start", &both, &both, None,
            Traced { code: None, why: "cargo is not installed".into(), ..failure() },
            Fault("4:", "cargo is not installed")),
    ] {
        let source = Source { changed: changed.map(String::from) };
        let tracer = tracer_fake::Fake::new([traced]);
        let config = JinConfig::default();
        let ctx = Execution {
            config: &config, tracked, evaluator: &source, state: Path::new("/nonexistent-listing/state"),
            tracer: &tracer, tools: None, events: None,
        };
        let error = Cargo::new(ctx, visible).trace_build(Path::new("/nonexistent-listing/a"), &[], SystemTime::UNIX_EPOCH, "listing-timeout")
            .err().expect(case);
        match expected {
            Build(reason) => assert_failure(case, error.into(), changed, reason),
            Fault(prefix, reason) => {
                let ListingError::Fatal(message) = ListingError::from(error) else { panic!("{case}: expected fatal error") };
                assert!(message.starts_with(prefix), "{case}: {message}");
                assert_eq!(message.matches(reason).count(), 1, "{case}: {message}");
            }
        }
    }
}
