// codechi:test zut
use super::*;

fn run(output: &str) -> TestRun {
    TestRun {
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), why: String::new(),
        output: output.into(), duration_ms: 1, rows: vec![], group: None,
    }
}

#[test]
fn merge_runs_keeps_results_in_file_order() {
    use RunError::{Bounded, Fatal, Learned, Partial};
    for (label, total, parts, expected) in [
        ("complete", 3, vec![(0..2, Ok(vec![run("a"), run("b")])), (2..3, Ok(vec![run("c")]))],
            Ok(vec![run("a"), run("b"), run("c")])),
        ("partial", 5, vec![(0..2, Ok(vec![run("a"), run("b")])), (2..4, Err(Partial(vec![None, Some(run("d"))])))],
            Err(Partial(vec![Some(run("a")), Some(run("b")), None, Some(run("d")), None]))),
        ("bounded", 4, vec![(0..1, Ok(vec![run("a")])),
            (1..3, Err(Bounded { message: "stop".into(), kept: vec![Some(run("b")), None] }))],
            Err(Bounded { message: "stop".into(), kept: vec![Some(run("a")), Some(run("b")), None, None] })),
        ("later fatal", 3, vec![(0..2, Ok(vec![run("a"), run("b")])), (2..3, Err(Fatal("failed".into())))],
            Err(Partial(vec![Some(run("a")), Some(run("b")), None]))),
        ("later learned", 3, vec![(0..2, Ok(vec![run("a"), run("b")])), (2..3, Err(Learned(vec!["bin".into()])))],
            Err(Partial(vec![Some(run("a")), Some(run("b")), None]))),
        ("first fatal", 2, vec![(0..1, Err(Fatal("failed".into())))], Err(Fatal("failed".into()))),
        ("first learned", 2, vec![(0..1, Err(Learned(vec!["bin".into()])))], Err(Learned(vec!["bin".into()]))),
        ("pending", 3, vec![(0..1, Ok(vec![run("a")])), (1..2, Err(RunError::unknown("b")))],
            Err(Partial(vec![Some(run("a")), None, None]))),
    ] {
        assert_eq!(merge_runs(total, parts), expected, "{label}");
    }
}
