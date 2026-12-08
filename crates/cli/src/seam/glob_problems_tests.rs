use super::glob_problems::glob_problems;
use super::unmatched_globs_tests::{one_check, read};
use checks::Problem;
use checks::CheckIndex;
use std::cell::OnceCell;

/// The problem at jin.toml:`line`:`col` for the glob `item`.
fn unmatched(line: usize, col: usize, item: &str) -> Problem {
    Problem {
        file: "jin.toml".into(),
        line,
        col,
        what: format!("covers \"{item}\" matches no file"),
        fix: "check the pattern".into(),
    }
}

#[test]
fn glob_problems_names_each_glob_matching_no_file() {
    let paths: Vec<String> =
        ["jin.toml", "src/a.rs", "gen1/x.txt", "validation/jin/demo/r.json"].map(String::from).to_vec();
    let not_checked_out: Vec<String> = paths.iter().cloned().chain(["out/a.rs".to_string()]).collect();
    let two = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = [\"b/*.rs\", \"c/*\"]\n\
               [[check]]\nid = \"b\"\nrun = \"cargo test\"\ncovers = [\"a/*.rs\"]\n";
    // the case, the check file's text, and the problems it gives against `paths` and `not_checked_out`.
    let rows: [(&str, String, Vec<Problem>); 7] = [
        ("a glob matching a checked-out file", one_check(r#"["src/*.rs"]"#), vec![]),
        ("a glob matching only a path not checked out", one_check(r#"["out/*.rs"]"#), vec![]),
        ("a glob matching nothing", one_check(r#"["src/*.rs", "none/*.rs"]"#), vec![unmatched(4, 23, "none/*.rs")]),
        (
            "only a path under validation/jin/",
            one_check(r#"["validation/*/demo"]"#),
            vec![unmatched(4, 11, "validation/*/demo")],
        ),
        ("a path item matching nothing", one_check(r#"["nothing"]"#), vec![]),
        ("the whole repository", "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n".to_string(), vec![]),
        (
            "two checks in order",
            two.to_string(),
            vec![unmatched(4, 11, "b/*.rs"), unmatched(4, 21, "c/*"), unmatched(8, 11, "a/*.rs")],
        ),
    ];
    for (case, text, want) in rows {
        let (files, checks) = read(&text);
        let places = checks.iter().map(|_| OnceCell::new()).collect::<Vec<_>>();
        let index = CheckIndex::new(&files);
        assert_eq!(glob_problems(&checks, &places, &index, &paths, &not_checked_out), want, "{case}");
    }
}
