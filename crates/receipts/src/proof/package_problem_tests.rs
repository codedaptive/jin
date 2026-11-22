use super::PackageProblem;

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
}
