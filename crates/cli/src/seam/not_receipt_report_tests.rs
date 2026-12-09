use super::not_receipt_report::not_receipt_report;
use crate::report::{CheckReport, Verdict};

fn problem(file: &str, what: &str) -> checks::Problem {
    checks::Problem { file: file.into(), line: 1, col: 1, what: what.into(), fix: "f".into() }
}

#[test]
fn not_receipt_report_is_unproven_naming_each_file() {
    let base = CheckReport {
        id: "demo".into(),
        kind: "command".into(),
        level: Some("unit".into()),
        verdict: Verdict::Receipt(receipts::Verdict::Proven),
        covers: vec!["src".into()],
        ..CheckReport::default()
    };
    let rows = [
        (
            "one file",
            vec![problem("validation/jin/demo/a.json", "is not JSON, so it is not a receipt")],
            "validation/jin/demo/a.json is not JSON, so it is not a receipt",
            vec!["validation/jin/demo/a.json"],
        ),
        (
            "two files",
            vec![
                problem("validation/jin/demo/a.json", "is not JSON, so it is not a receipt"),
                problem("validation/jin/demo/b.json", "is not a receipt: missing field `code`"),
            ],
            "validation/jin/demo/a.json is not JSON, so it is not a receipt; validation/jin/demo/b.json is not a \
             receipt: missing field `code`",
            vec!["validation/jin/demo/a.json", "validation/jin/demo/b.json"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, problems, reason, files) in rows {
        let want = CheckReport {
            id: "demo".into(),
            kind: "command".into(),
            level: Some("unit".into()),
            verdict: Verdict::Unproven,
            covers: vec!["src".into()],
            reason: Some(reason.into()),
            not_receipts: files.into_iter().map(String::from).collect(),
            ..CheckReport::default()
        };
        let got = not_receipt_report(base.clone(), &problems);
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
