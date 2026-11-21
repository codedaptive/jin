use super::{PackageProblem, ProofError};

fn takes_str(why: &str) -> String {
    why.to_owned()
}

#[test]
fn package_problem_gives_its_why_as_text() {
    let problem = PackageProblem {
        file: "pkg/tensile.toml".into(),
        line: 2,
        col: 6,
        why: "no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also".into(),
    };
    let expected = "no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also";
    assert_eq!(problem.to_string(), expected);
    assert_eq!(&*problem, expected);
    // The shape cli matches with: `&why` must coerce to `&str`.
    let text = match ProofError::Package(problem) {
        ProofError::Package(why) => takes_str(&why),
        other => other.to_string(),
    };
    assert_eq!(text, expected);
}
