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

fn not_json_problem() -> Problem {
    Problem {
        file: "validation/jin/a/y.json".into(),
        line: 1,
        col: 1,
        what: "is not JSON, so it is not a receipt".into(),
        fix: "only ccjin writes under validation/jin/: restore the file from git, or remove it".into(),
    }
}

/// One row: its name, the refused files and the answer the contract gives.
type Row = (&'static str, Vec<ReceiptFileError>, Option<SeamError>);

#[test]
fn an_io_refusal_is_could_not_finish_with_proven_fix_unless_another_problem_gives_two() {
    let rows: Vec<Row> = vec![
        ("none", vec![], None),
        ("io alone", vec![io()], Some(SeamError::Unreadable(vec![io_problem()]))),
        ("io and not json", vec![io(), not_json()], Some(SeamError::Problems(vec![not_json_problem(), io_problem()]))),
        ("not json alone", vec![not_json()], Some(SeamError::Problems(vec![not_json_problem()]))),
    ];
    let mut failures = Vec::new();
    for (name, refused, want) in rows {
        let got = proven_refusals(Path::new("/repo"), Vec::new(), &refused);
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
