// codechi:test zut
use super::reason_kept;
use cjin_rows::Reason;

#[test]
fn skips_keep_no_reason() {
    let swift = "the test was skipped when run, so it proves nothing";
    let cut = format!("{swift:x<32768}{}{}", cjin_rows::cut_marker(5), "x".repeat(32_768));
    let cases = [
        (None, "fail", "", Some(Reason::Exit(3)), Some(Reason::Exit(3))),
        (None, "skipped", "", Some(Reason::Exit(3)), None),
        (Some("swift"), "error", swift, Some(Reason::Exit(3)), None),
        (None, "error", swift, Some(Reason::Exit(3)), Some(Reason::Exit(3))),
        (Some("swift"), "error", cut.as_str(), Some(Reason::Exit(3)), None),
        (None, "pass", "", None, None),
    ];
    let wrong: Vec<_> = cases.iter()
        .filter_map(|(kind, outcome, output, reason, expected)| {
            let found = reason_kept(*kind, outcome, "a", output, reason.as_ref());
            (found != expected.as_ref()).then_some((outcome, output, found, expected))
        }).collect();
    assert!(wrong.is_empty(), "(outcome, output, found, expected): {wrong:#?}");
}
