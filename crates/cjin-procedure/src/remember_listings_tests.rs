use super::terminal_reason;
use cjin_discovery::Refused;
use cjin_runner::StopKind;

#[test]
fn terminal_reasons_belong_only_to_their_source() {
    let refused = Refused {
        stopped: Some(("py:b".into(), "listing-timeout".into(), StopKind::Ended)),
        unkept: vec![("py:a".into(), "py:a: input changed".into(), Vec::new())],
        ..Default::default()
    };
    for (source, reason) in [
        ("py:a", Some("py:a: input changed")),
        ("py:b", Some("listing-timeout")),
        ("py:ab", None),
    ] {
        assert_eq!(terminal_reason(&refused, source), reason, "{source}");
    }
}
