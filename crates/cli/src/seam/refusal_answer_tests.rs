use super::refusal_answer::refusal_answer;
use super::SeamError;
use crate::report::Problem;

fn bad_key() -> Problem {
    Problem {
        file: "jin.toml".into(),
        line: 4,
        col: 1,
        what: "unknown key cmd".into(),
        fix: "use command".into(),
    }
}

fn unreadable() -> Problem {
    Problem {
        file: "validation/jin/a/x.json".into(),
        line: 1,
        col: 1,
        what: "cannot be read: bad object".into(),
        fix: "repair the repository".into(),
    }
}

/// One row: its name, the problems, the unreadable files and the answer the contract gives.
type Row = (&'static str, Vec<Problem>, Vec<Problem>, Option<SeamError>);

#[test]
fn an_unreadable_file_is_could_not_finish_only_when_nothing_else_is_wrong() {
    let rows: Vec<Row> = vec![
        ("none", vec![], vec![], None),
        ("unreadable only", vec![], vec![unreadable()], Some(SeamError::Unreadable(vec![unreadable()]))),
        (
            "problem and unreadable",
            vec![bad_key()],
            vec![unreadable()],
            Some(SeamError::Problems(vec![bad_key(), unreadable()])),
        ),
        ("problem only", vec![bad_key()], vec![], Some(SeamError::Problems(vec![bad_key()]))),
    ];
    let mut failures = Vec::new();
    for (name, problems, unreadable, want) in rows {
        let got = refusal_answer(problems, unreadable);
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
