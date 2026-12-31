// codechi:test zut
use super::Evaluator;
use cjin_tree::CommitTree;
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn passes_over_respects_state_and_tracked_children() {
    let top = Path::new("/cjin-zut/top");
    let disk = Evaluator::new(top).excluding(top.join("state"));
    let tracked = BTreeSet::from([".github/w.yml".to_owned(), "crates/a/target/f".to_owned()]);
    let visible = Evaluator::with_visible(top, CommitTree::from_paths(tracked.iter()), &tracked);
    for (evaluator, rel, folder, passed) in [
        (&disk, "state", true, true),
        (&visible, ".venv", true, true),
        (&visible, ".github", true, false),
        (&visible, ".env", false, false),
        (&visible, "target", true, true),
        (&visible, "crates/a/target", true, false),
        (&visible, "src/__pycache__", true, true),
        (&visible, "src", true, false),
    ] {
        assert_eq!(evaluator.passes_over(rel, folder), passed, "{rel}");
    }
}
