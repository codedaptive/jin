use super::proven_refusals::proven_refusals;
use super::SeamError;
use crate::report::Problem;
use receipts::ReceiptFileError;
use std::path::{Path, PathBuf};

const PROVEN_FIX: &str = "git cannot read this receipt at the commit: find the damaged objects with git fsck and \
                          restore them, then run ccjin proven again";

fn io() -> ReceiptFileError {
    ReceiptFileError::Io { path: PathBuf::from("/repo/validation/jin/a/x.json"), error: "denied".into() }
}

fn not_json() -> ReceiptFileError {
    ReceiptFileError::NotJson { path: PathBuf::from("/repo/validation/jin/a/y.json") }
}

fn io_problem() -> Problem {
    Problem {
        file: "validation/jin/a/x.json".into(),
        line: 1,
        col: 1,
        what: "cannot be read: denied".into(),
        fix: PROVEN_FIX.into(),
    }
}

fn commit_problem() -> Problem {
    Problem { file: "jin.toml".into(), line: 2, col: 1, what: "no run".into(), fix: "add run".into() }
}

/// One row: its name, the commit's problems, the refused files and the answer the contract gives.
type Row = (&'static str, Vec<Problem>, Vec<ReceiptFileError>, Option<SeamError>);

#[test]
fn an_io_refusal_is_could_not_finish_with_proven_fix_unless_another_problem_gives_two() {
    let rows: Vec<Row> = vec![
        ("none", vec![], vec![], None),
        ("io alone", vec![], vec![io()], Some(SeamError::Unreadable(vec![io_problem()]))),
        ("io and not json", vec![], vec![io(), not_json()], Some(SeamError::Unreadable(vec![io_problem()]))),
        ("not json alone", vec![], vec![not_json()], None),
        (
            "a commit problem, io and not json",
            vec![commit_problem()],
            vec![not_json(), io()],
            Some(SeamError::Problems(vec![commit_problem(), io_problem()])),
        ),
    ];
    let mut failures = Vec::new();
    for (name, problems, refused, want) in rows {
        let got = proven_refusals(Path::new("/repo"), problems, &refused);
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
