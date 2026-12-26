// codechi:test zut
use crate::{at_bound, stopped_at_bound, Ended};
use cjin_ting::{NotReady, TingError};
use std::time::Duration;

#[test]
fn distinguishes_build_and_listing_bounds_from_other_stops() {
    let ended = |bounded| Ended {
        status: None, bounded, cut: false, stdout: String::new(), stderr: String::new(),
        limit: Duration::from_secs(5), held: false, stop: None, fault: None,
    }.output("x", "build-timeout").unwrap_err();
    let rows = [
        ("bounded build", ended(true), true),
        ("runner stopped at the bound", "the Cargo build was stopped at the bound --within gave this invocation, with every process it \
          started. Give a larger --within, or none.".into(), true),
        ("unbounded build", ended(false), false),
        ("exit status", "x exited with exit status: 1:\nb".into(), false),
        ("build failure before bound", "1:the Cargo build failed : error: x was stopped at the bound --within gave this invocation".into(), false),
        ("listing stopped at the bound", stopped_at_bound("t", Duration::from_secs(1)), true),
        ("Ting stopped at the bound", NotReady::StoppedAtBound.to_string(), true),
        ("Ting stopped at the bound, wrapped", format!("ting:{}", NotReady::StoppedAtBound), true),
        ("Ting stopped at the bound, as a placement error", TingError::NotReady(NotReady::StoppedAtBound).to_string(), true),
        ("git stopped at the bound", crate::stopped_text("git ls-files", Duration::from_secs(1), true, "x"), true),
        ("Ting stop behind a found failure", format!("1:{}", TingError::NotReady(NotReady::StoppedAtBound)), false),
        ("silent read of 3 s", NotReady::Silent(3).to_string(), false),
        ("silent read of 1 s", NotReady::Silent(1).to_string(), false),
        ("not asked past until", cjin_ting::NOT_ASKED_PAST_DEADLINE.into(), false),
        ("idle incomplete", NotReady::Incomplete("partial".into()).to_string(), false),
        ("reindex recommended", NotReady::Stale("reindex recommended".into()).to_string(), false),
        ("worktree mismatch", NotReady::Failed("ccting status answered from another worktree's index: /other".into()).to_string(), false),
        ("unknown state", NotReady::Incomplete("ccting status gave a state Jin does not know: {}".into()).to_string(), false),
        ("plain failure", "4:git failed".into(), false),
    ];
    let mut failures = Vec::new();
    for (label, message, expected) in rows {
        let actual = at_bound(&message);
        if actual != expected {
            failures.push(format!("{label}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
