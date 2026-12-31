use super::StoreCall;
use std::sync::mpsc;

#[test]
fn results_unreadable() {
    for (ids, expected) in [
        (
            vec!["r7".to_owned()],
            "the result r7 of p:gone is one Jin cannot read or use (its output cannot be read): it is missing, and forget leaves it.",
        ),
        (
            vec!["r7".to_owned(), "r2".to_owned()],
            "the results r7, r2 of p:gone are ones Jin cannot read or use (their output cannot be read): they are missing, and forget leaves them.",
        ),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::RunsTests, move |line| send.send(line.to_owned()).unwrap());
        call.results_unreadable("p:gone", &ids);
        assert_eq!(lines.try_iter().collect::<Vec<_>>(), [expected], "{ids:?}");
    }
}
