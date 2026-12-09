use super::refuse_problems::refuse_problems;
use super::SeamError;
use crate::report::Problem;
use checks::Checked;

#[test]
fn refuse_problems_refuses_every_problem_in_order() {
    let problem = |file: &str, line: usize, what: &str| checks::Problem {
        file: file.into(),
        line,
        col: 2,
        what: what.into(),
        fix: "fix it".into(),
    };
    let rows: [(&str, Checked, Result<(), SeamError>); 2] = [
        ("no problems", Checked::default(), Ok(())),
        (
            "two problems",
            Checked {
                checks: Vec::new(),
                problems: vec![problem("a/jin.toml", 3, "first"), problem("jin.toml", 1, "second")],
            },
            Err(SeamError::Problems(vec![
                Problem { file: "a/jin.toml".into(), line: 3, col: 2, what: "first".into(), fix: "fix it".into() },
                Problem { file: "jin.toml".into(), line: 1, col: 2, what: "second".into(), fix: "fix it".into() },
            ])),
        ),
    ];
    for (name, checked, want) in rows {
        assert_eq!(refuse_problems(&checked), want, "{name}");
    }
}
