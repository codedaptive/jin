use super::*;
use std::sync::mpsc;

#[test]
fn missing() {
    for (why, reason) in [
        (format!("4:reading: {}", Unusable::new("budget")), "budget"),
        ("4:locked".into(), "locked"),
        ("path 4:gone".into(), "path 4:gone"),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
        call.missing(&why);
        call.missing("later");
        call.missing("last");
        assert!(call.unusable());
        let messages: Vec<_> = lines.try_iter().collect();
        assert_eq!(messages.len(), 1, "{why}");
        assert!(messages[0].contains(&format!("({reason})")), "{why}");
    }
}

#[test]
fn or_missing() {
    for (already, input, expected, notices) in [
        (false, Ok(7), Ok(7), 0),
        (false, Err("other".into()), Err("other".into()), 0),
        (false, Err(Unusable::new("broken").into()), Ok(0), 1),
        (true, Ok(8), Ok(0), 1),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |_| send.send(()).unwrap());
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
