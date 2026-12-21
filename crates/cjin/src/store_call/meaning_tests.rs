// codechi:test zut
use super::{CallKind, StoreCall};
use std::sync::mpsc;

#[test]
fn meaning_says_what_an_unusable_store_means_for_the_call() {
    for (kind, meaning) in [
        (CallKind::RunsTests, "the tests it would have answered for run fresh"),
        (CallKind::Init, "it cannot keep the test listings it made"),
        (CallKind::Show, "it cannot show the findings and results the store holds"),
        (CallKind::Prune, "it cannot prune the store"),
        (CallKind::Proven, "it cannot answer from the receipts the store holds"),
        (CallKind::Forget, "it cannot clear the results the store holds"),
        (CallKind::TestsFor, "it cannot name the tests the store records for these files"),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(kind, move |line| send.send(line.to_owned()).unwrap());
        call.missing("4:locked");
        assert_eq!(
            lines.try_iter().collect::<Vec<_>>(),
            vec![format!("Jin cannot use its store for this call (locked): {meaning}, and this call saves nothing to it.")],
            "{kind:?}"
        );
    }
}
