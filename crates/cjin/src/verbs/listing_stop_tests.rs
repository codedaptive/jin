// codechi:test zut
use cjin_discovery::Refused;
use cjin_runner::{RunFault, StopKind};

#[test]
fn listing_stop_preserves_the_kind_unless_a_build_failed() {
    for (row, stopped, fatal, expected, exit) in [
        ("told", Some(("py:tests", "listing stopped", StopKind::Ended)), None, Some(RunFault::Stopped(StopKind::Ended, "listing stopped".into())), Some(5)),
        ("bound", Some(("py:tests", "listing at bound", StopKind::Bound)), None, Some(RunFault::Stopped(StopKind::Bound, "listing at bound".into())), None),
        ("build failure outranks stop", Some(("py:tests", "listing stopped", StopKind::Ended)), Some("1:build failed"), None, None),
        ("no stop", None, None, None, None),
    ] {
        let refused = Refused {
            stopped: stopped.map(|(source, text, kind)| (source.into(), text.into(), kind)),
            fatal: fatal.map(str::to_owned),
            ..Refused::default()
        };
        let result = super::listing_stop::listing_stop(&refused);
        assert_eq!(result, expected, "{row}");
        if let Some(code) = exit {
            assert_eq!(crate::error_exit::error_exit(result.as_ref().unwrap(), true, false).0, code, "{row}");
        }
    }
}
