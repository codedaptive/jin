// codechi:test zut
use super::reason_kept;
use cjin_rows::Reason;

#[test]
fn skips_keep_no_reason() {
    let cases = [
        ("fail", "", Some(Reason::Exit(3)), Some(Reason::Exit(3))),
        ("skipped", "", Some(Reason::Exit(3)), None),
        ("error", "the test was skipped when run, so it proves nothing", Some(Reason::Exit(3)), None),
        ("pass", "", None, None),
    ];
    let wrong: Vec<_> = cases.iter()
        .filter_map(|(outcome, output, reason, expected)| {
            let found = reason_kept(outcome, "a", output, reason.as_ref());
            (found != expected.as_ref()).then_some((outcome, output, found, expected))
        }).collect();
    assert!(wrong.is_empty(), "(outcome, output, found, expected): {wrong:#?}");
}
