use super::place_slashes::place_slashes;

#[test]
fn each_backslash_in_a_place_becomes_a_slash() {
    let rows = [
        ("cargo path:line:col", r"src\lib.rs:5:9", "src/lib.rs:5:9"),
        ("go name.go:line", r"pkg\a_test.go:12", "pkg/a_test.go:12"),
        ("swift path:line", r"Tests\ATests\a.swift:7", "Tests/ATests/a.swift:7"),
        ("swift path:line:col", r"Tests\ATests\a.swift:7:3", "Tests/ATests/a.swift:7:3"),
        ("vitest path:line:col", r"src\a.test.ts:5:9", "src/a.test.ts:5:9"),
        ("junit file alone", r"src\test\A.java", "src/test/A.java"),
        ("junit file:line", r"src\test\A.java:42", "src/test/A.java:42"),
        ("drive letter", r"C:\x\a.rs:5:9", "C:/x/a.rs:5:9"),
        ("no backslash", "src/lib.rs:5:9", "src/lib.rs:5:9"),
    ];
    for (case, place, expected) in rows {
        assert_eq!(place_slashes(place), expected, "{case}");
    }
}
