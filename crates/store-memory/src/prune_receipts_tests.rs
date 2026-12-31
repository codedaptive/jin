// codechi:test zut
use super::{prune_receipts, State};
use cjin_store::Receipt;

#[test]
fn a_kept_receipt_keeps_its_child_wherever_the_child_stands() {
    for (with_parent, removed, kept) in [
        (true, 0, vec!["y", "y1", "y2", "p", "c", "c1", "c2"]),
        (false, 2, vec!["y1", "y2", "c1", "c2"]),
    ] {
        let mut state = State::default();
        for (id, node, code, child) in [
            ("y", "y", "c0", None), ("y1", "y", "c1", None), ("y2", "y", "c2", None),
            ("p", "p", "c0", Some("c")), ("c", "c", "c0", Some("y")),
            ("c1", "c", "c1", None), ("c2", "c", "c2", None),
        ] {
            if id == "p" && !with_parent {
                continue;
            }
            let receipt = Receipt::new(node.into(), "zut".into(), code.into(), Default::default(), Default::default(),
                vec![], child.into_iter().map(|key| (key.into(), "pass".into())).collect()).unwrap();
            state.receipts.push((id.into(), receipt));
        }
        assert_eq!(prune_receipts(&mut state, &Default::default()), removed, "with_parent={with_parent}");
        assert_eq!(state.receipts.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), kept, "with_parent={with_parent}");
    }
}
