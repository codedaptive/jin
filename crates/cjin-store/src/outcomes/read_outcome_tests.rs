// codechi:test zut
use super::read_outcome;
use cjin_rows::{cut_marker, CUT_SIDE};

#[test]
fn reads_skips_only_from_applicable_whole_output() {
    let cargo = "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    let swift = "the test was skipped when run, so it proves nothing";
    let cut = format!("{swift:x<CUT_SIDE$}{}{}", cut_marker(5), "t".repeat(CUT_SIDE));
    for (kind, outcome, output, expected) in [
        (Some("cargo"), "error", cargo, "skipped"),
        (None, "error", cargo, "error"),
        (Some("swift"), "error", swift, "skipped"),
        (Some("cargo"), "error", swift, "error"),
        (Some("swift"), "pass", swift, "pass"),
        (Some("swift"), "error", cut.as_str(), "error"),
    ] {
        assert_eq!(read_outcome(kind, outcome.into(), "rs:pkg/test/target::m::t", output), expected, "{kind:?} {outcome} {expected}");
    }
}
