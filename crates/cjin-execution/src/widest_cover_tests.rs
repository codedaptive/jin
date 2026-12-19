// codechi:test zut
use super::{widest_cover, Execution, Row, LIST, WT};
use crate::execute::tests::Source;
use std::path::Path;

#[test]
fn tracked_files_and_each_ancestor_once() {
    for (files, expected) in [
        (vec![], vec![Row::new(LIST, "", "fixed")]),
        (vec!["a.rs", "x/y/z.rs"], vec![
            Row::new(WT, "a.rs", "fixed"), Row::new(WT, "x/y/z.rs", "fixed"),
            Row::new(LIST, "", "fixed"), Row::new(LIST, "x", "fixed"), Row::new(LIST, "x/y", "fixed"),
        ]),
    ] {
        let ctx = Execution {
            config: &Default::default(), tracked: &files.into_iter().map(String::from).collect(),
            evaluator: &Source::default(), state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]),
            tools: None, events: None,
        };
        assert_eq!(widest_cover(&ctx), expected);
    }
}
