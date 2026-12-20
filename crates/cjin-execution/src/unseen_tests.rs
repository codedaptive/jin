// codechi:test zut
use super::unseen;
use crate::execute::tests::Source;
use crate::Execution;
use cjin_rows::{Row, OUT};
use std::collections::BTreeSet;
use std::path::Path;
use tracer_fake::Fake;

#[test]
fn unseen_separates_start_failures_compilers_and_other_causes() {
    let tracer = Fake::new([]);
    let source = Source::default();
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
        state: Path::new("/state"), tracer: &tracer, events: None,
    };
    let mut failed = Vec::new();
    for (label, entries, expected_causes, expected_line, expected_rows) in [
        ("first failure", vec!["a (TracerCannotStart: first)", "b (TracerCannotStart: second)"], vec![],
            Some("runner: tracer could not start: first; ran untraced, results cover every tracked file: t1, t2"), vec![]),
        ("compiler", vec!["/usr/bin/ld (Protected)"], vec![], None, vec![Row::new(OUT, "/usr/bin/ld", "fixed")]),
        ("deduplicated", vec!["z (ReadLost)", "child (ReadLost)", "child (ReadLost)"],
            vec!["child (ReadLost)", "z (ReadLost)"], None, vec![]),
        ("rustdoc", vec!["rustdoc (NotInjected)", "rustdoc (NotInjected)", "myrustdoc (NotInjected)", "rustdoc (ReadLost)"],
            vec!["myrustdoc (NotInjected)", "rustdoc (ReadLost)"], None, vec![]),
        ("mixed doc", vec!["/bin/rustdoc (Protected)", "child (ReadLost)", "tool (NotInjected)"],
            vec!["child (ReadLost)", "tool (NotInjected)"], None, vec![]),
        ("doc origin", vec!["child (OriginUnknown)", "child (OriginUnknown)"],
            vec!["child (OriginUnknown)"], None, vec![]),
        ("non-doc origin", vec!["child (OriginUnknown)"], vec!["child (OriginUnknown)"], None, vec![]),
        ("empty", vec![], vec![], None, vec![]),
    ] {
        let entries: Vec<String> = entries.into_iter().map(String::from).collect();
        let mut rows = Vec::new();
        let mut notes = Vec::new();
        let (causes, line) = unseen(
            &ctx, &entries, &BTreeSet::new(), &mut rows, "runner", &["t1".into(), "t2".into()],
            matches!(label, "mixed doc" | "doc origin"), &mut notes,
        );
        let expected_notes = match label {
            "rustdoc" | "mixed doc" | "doc origin" => vec!["t1, t2 (inputs not known): results cover every tracked file"],
            _ => vec![],
        };
        if causes != expected_causes || line.as_deref() != expected_line || rows != expected_rows || notes != expected_notes {
            failed.push(format!("{label}: {causes:?}, {line:?}, {rows:?}, {notes:?}"));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
