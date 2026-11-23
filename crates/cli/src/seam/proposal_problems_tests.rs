use super::proposal_problems::proposal_problems;
use checks::{CheckFile, Problem};

const PROPOSAL: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n[[check]]\nid = \"b\"\nrun = \"cargo test\"\n";

/// The ids of the proposal's checks, or the problems it brings.
type Answer = Result<Vec<String>, Vec<Problem>>;

fn file(path: &str, text: &str) -> CheckFile {
    CheckFile { path: path.to_string(), text: text.to_string() }
}

#[test]
fn proposal_problems_blocks_only_on_what_the_proposal_brings() {
    let ids = || Ok(vec!["a".to_string(), "b".to_string()]);
    let duplicate = Problem {
        file: "tensile.toml".to_string(),
        line: 5,
        col: 6,
        what: "the id `b` is used twice: here and at sub/tensile.toml:2:6".to_string(),
        fix: "give each check its own id".to_string(),
    };
    // the existing check files, then the answer for PROPOSAL read beside them.
    let rows: [(Vec<CheckFile>, Answer); 3] = [
        (vec![], ids()),
        (vec![file("sub/tensile.toml", "[[check]]\nid = \"b\"\nrun = \"cargo test\"\n")], Err(vec![duplicate])),
        (vec![file("sub/tensile.toml", "[[check]]\nid = \"q\"\nrun = \"cargo test\"\nkind = \"bad\"\n")], ids()),
    ];
    for (existing, want) in rows {
        assert_eq!(proposal_problems(&existing, PROPOSAL, &|_| false), want, "existing {existing:?}");
    }
}
