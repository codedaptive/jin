use std::path::Path;

use super::reach_command::reach_command;

fn words(text: &[&str]) -> Vec<String> {
    text.iter().map(|word| word.to_string()).collect()
}

/// (run words, files, run words expected).
type Row<'a> = (&'a [&'a str], &'a [&'a str], Option<&'a [&'a str]>);

#[test]
fn reach_command_runs_the_packages_holding_the_files() {
    let pkg_b: &[&str] = &["pkg/a_test.go", "b_test.go"];
    let one: &[&str] = &["pkg/a_test.go"];
    let rows: [Row<'_>; 15] = [
        (&["go", "test", "-count", "1", "./..."], pkg_b, Some(&["go", "test", "./pkg", ".", "-count", "1"])),
        (&["go", "test"], &["a/x_test.go", "a/y_test.go", "c/d/z_test.go"], Some(&["go", "test", "./a", "./c/d"])),
        (&["go", "test", "./...", "./cmd"], one, Some(&["go", "test", "./pkg"])),
        (&["go", "test", "-v", "-race", "./..."], one, Some(&["go", "test", "./pkg", "-v", "-race"])),
        (&["go", "test", "-run=TestA", "./..."], one, Some(&["go", "test", "./pkg", "-run=TestA"])),
        (
            &["go", "test", "-tags", "e2e", "-json", "./..."],
            one,
            Some(&["go", "test", "./pkg", "-tags", "e2e", "-json"]),
        ),
        (
            &["go", "test", "./...", "-args", "-flag", "./data"],
            one,
            Some(&["go", "test", "./pkg", "-args", "-flag", "./data"]),
        ),
        (
            &["env", "CGO_ENABLED=0", "go", "test", "./..."],
            one,
            Some(&["env", "CGO_ENABLED=0", "go", "test", "./pkg"]),
        ),
        (&["go", "test", "./..."], &[], None),
        (&["go", "test", "./..."], &["pkg/a_test.go", "pkg/a.go"], None),
        (&["go", "test", "./..."], &["testdata/in.txt"], None),
        (&["make", "test"], one, None),
        (&["env", "make", "go", "test"], one, None),
        (&["sh", "-c", "go test ./..."], one, None),
        (&["go", "vet", "./..."], one, None),
    ];
    for (run, files, expected) in rows {
        assert_eq!(
            reach_command(&words(run), &words(files), Path::new("/repo"), true),
            expected.map(words),
            "{run:?} {files:?}"
        );
    }
}
