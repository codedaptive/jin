use super::{keep_fatal, Refused};

#[test]
fn keep_fatal_prioritizes_builds_and_keeps_the_first_tie() {
    let named = "x\ntool fault: tool-missing; slower path: y";
    let internal = "bad root\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (causes, fatal, faulted, messages) in [
        (
            vec!["bad root"],
            "4:bad root\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
            vec![],
            vec!["a: bad root"],
        ),
        (
            vec!["bad root", "1:compile"],
            "1:compile",
            vec![("a".to_owned(), internal.to_owned())],
            vec!["b: 1:compile"],
        ),
        (
            vec!["1:compile", named],
            "1:compile",
            vec![("b".to_owned(), "x\ntool fault: tool-missing; slower path: y".to_owned())],
            vec!["a: 1:compile"],
        ),
        (
            vec!["1:compile", "1:link"],
            "1:compile",
            vec![],
            vec!["a: 1:compile", "b: 1:link"],
        ),
        (
            vec![named, "bad root"],
            "4:x\ntool fault: tool-missing; slower path: y",
            vec![],
            vec!["a: x\ntool fault: tool-missing; slower path: y", "b: bad root"],
        ),
        (
            vec![named, "bad root", "1:compile"],
            "1:compile",
            vec![("a".to_owned(), named.to_owned()), ("b".to_owned(), internal.to_owned())],
            vec!["c: 1:compile"],
        ),
    ] {
        let mut refused = Refused::default();
        let mut held = Vec::new();
        for (source, &cause) in ["a", "b", "c"].into_iter().zip(&causes) {
            keep_fatal(&mut refused, &mut held, source.into(), format!("{source}: {cause}"), cause.into());
        }
        assert_eq!(refused.fatal.as_deref(), Some(fatal), "{causes:?}");
        assert_eq!(refused.faulted, faulted, "{causes:?}");
        assert_eq!(refused.messages, messages, "{causes:?}");
    }
}
