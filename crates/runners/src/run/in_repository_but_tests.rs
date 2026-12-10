use super::in_repository_but::in_repository_but;

#[test]
fn in_repository_but_cases() {
    let cases = [
        ("./x.sh", "missing", "./x.sh is in the repository but missing"),
        ("tools/pytest", "cannot be executed", "tools/pytest is in the repository but cannot be executed"),
    ];
    for (program, lack, want) in cases {
        assert_eq!(in_repository_but(program, lack), want, "{program} / {lack}");
    }
}
