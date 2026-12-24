// codechi:test zit
use cjin_evaluator::{Evaluator, SetupFault};
use cjin_rows::RowSource;
use std::path::{Path, PathBuf};

#[test]
fn set_up_rows() {
    let missing = "/no-such-top/w";
    let rows = [
        ("a top that resolves", "/", Ok(PathBuf::from("/"))),
        (
            "a top that does not exist",
            missing,
            Err(vec![SetupFault::WorktreeUnresolved {
                folder: PathBuf::from(missing),
                error: Path::new(missing).canonicalize().unwrap_err().to_string(),
            }]),
        ),
    ];
    for (case, top, expected) in rows {
        let got = Evaluator::new(Path::new(top)).set_up().map(|eval| eval.top().to_path_buf());
        assert_eq!(got, expected, "{case}");
    }
}
