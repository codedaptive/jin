use super::init_stop::init_stop;
use cjin_discovery::Refused;

#[test]
fn stop_of_prioritizes_failed_builds() {
    let cases = [
        ("no stop", Refused::default(), None),
        ("stop", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            ..Default::default()
        }, Some("told to stop")),
        ("failed build", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }, Some("1:the build failed")),
        ("tool fault", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            fatal: Some("4:x\ntool fault: internal; slower path: y".into()),
            ..Default::default()
        }, Some("told to stop")),
    ];
    let results: Vec<_> = cases.into_iter().map(|(name, refused, expected)| {
        (name, init_stop(&refused), expected.map(str::to_string))
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(results.is_empty(), "failed rows (name, actual, expected): {results:#?}");
}
