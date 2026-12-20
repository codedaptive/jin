// codechi:test zut
use super::*;
use std::sync::mpsc;

#[test]
fn or_missing() {
    for (already, input, expected, notices) in [
        (false, Ok(7), Ok(7), 0),
        (false, Err("other".into()), Err("other".into()), 0),
        (false, Err(Unusable::new("broken").into()), Ok(0), 1),
        (true, Ok(8), Ok(0), 1),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::RunsTests, move |_| send.send(()).unwrap());
        if already {
            call.missing("earlier");
        }
        let result = call.or_missing(|| {
            assert!(!already);
            input
        });
        assert_eq!(result, expected);
        assert_eq!(lines.try_iter().count(), notices);
        assert_eq!(call.unusable(), notices != 0);
    }
}
