// codechi:test zut
use super::{widest_cover, Execution, Row, WT};
use crate::execute::tests::Source;
use cjin_rows::{LIST, OUT};
use std::path::Path;

#[test]
fn tracked_then_listed_then_outside_in_order() {
    let mut mismatches = Vec::new();
    for (label, files, listed, outside, expected) in [
        ("empty", vec![], vec![], vec![], vec![]),
        ("distinct listed paths", vec!["a.rs", "x/y/z.rs"],
            vec![Row::new(LIST, "other", "l1"), Row::new(LIST, "", "l2")],
            vec![Row::new(OUT, "/outside/model.bin", "m"), Row::new(OUT, "/outside", "n")],
            vec![Row::new(WT, "a.rs", "fixed"), Row::new(WT, "x/y/z.rs", "fixed"),
                Row::new(LIST, "other", "l1"), Row::new(LIST, "", "l2"),
                Row::new(OUT, "/outside/model.bin", "m"), Row::new(OUT, "/outside", "n")]),
    ] {
        let mut source = Source::default();
        source.listed = listed;
        let ctx = Execution {
            config: &Default::default(), tracked: &files.into_iter().map(String::from).collect(),
            evaluator: &source, state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]),
            tools: None, events: None,
        };
        let actual = widest_cover(&ctx, &outside);
        if actual != expected {
            mismatches.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}
