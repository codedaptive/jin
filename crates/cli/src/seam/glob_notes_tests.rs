use super::glob_notes::glob_notes;
use super::unmatched_globs_tests::{one_check, read};
use checks::CheckIndex;
use std::cell::OnceCell;

#[test]
fn glob_notes_names_each_glob_matching_only_files_not_checked_out() {
    let paths: Vec<String> = ["jin.toml", "src/a.rs"].map(String::from).to_vec();
    let not_checked_out: Vec<String> = ["jin.toml", "src/a.rs", "out/a.rs", "out/b.txt"].map(String::from).to_vec();
    let two = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = [\"src/*.rs\"]\n\
               [[check]]\nid = \"b\"\nrun = \"cargo test\"\ncovers = [\"out/*.rs\"]\n";
    let note = |place: &str, item: &str| format!("jin.toml:{place}  covers \"{item}\" matches no checked-out file");
    // the case, the check file's text, and the notes of each check against `paths` and `not_checked_out`.
    let rows: [(&str, String, Vec<Vec<String>>); 5] = [
        ("only not checked out", one_check(r#"["out/*.rs"]"#), vec![vec![note("4:11", "out/*.rs")]]),
        ("a checked-out match", one_check(r#"["src/*.rs"]"#), vec![vec![]]),
        ("nothing anywhere", one_check(r#"["none/*.rs"]"#), vec![vec![]]),
        (
            "two items",
            one_check(r#"["out/*.rs", "src/*.rs", "out/b*"]"#),
            vec![vec![note("4:11", "out/*.rs"), note("4:35", "out/b*")]],
        ),
        ("one entry per check", two.to_string(), vec![vec![], vec![note("8:11", "out/*.rs")]]),
    ];
    for (case, text, want) in rows {
        let (files, checks) = read(&text);
        let places = checks.iter().map(|_| OnceCell::new()).collect::<Vec<_>>();
        let index = CheckIndex::new(&files);
        assert_eq!(glob_notes(&checks, &places, &index, &paths, &not_checked_out), want, "{case}");
    }
}
