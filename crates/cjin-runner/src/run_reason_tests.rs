use super::run_reason;
use cjin_rows::Reason::*;

#[test]
fn reason_precedence() {
    for (clear, code, signal, limit, expected) in [
        (true, Some(0), None, true, Limit),
        (true, Some(101), None, false, Reported),
        (true, None, Some(9), false, Reported),
        #[cfg(unix)]
        (false, None, Some(11), false, Signal("SIGSEGV".into())),
        #[cfg(unix)]
        (false, None, Some(6), false, Signal("SIGABRT".into())),
        #[cfg(unix)]
        (false, None, Some(9), false, Signal("SIGKILL".into())),
        #[cfg(not(unix))]
        (false, None, Some(9), false, Signal("9".into())),
        (false, Some(101), Some(200), false, Signal("200".into())),
        (false, Some(101), None, false, Exit(101)),
        (false, Some(0), None, false, Unclear),
        (false, None, None, false, Unclear),
    ] {
        assert_eq!(run_reason(clear, code, signal, limit), expected, "{clear} {code:?} {signal:?} {limit}");
    }
}
