use super::ignore_matches;

#[test]
fn a_pattern_without_slash_matches_the_last_component_anywhere() {
    assert!(ignore_matches("notes.txt", "notes.txt"));
    assert!(ignore_matches("notes.txt", "docs/deep/notes.txt"));
    assert!(ignore_matches("*.log", "build/out.log"));
    assert!(!ignore_matches("notes.txt", "notes.txt/inner"));
    assert!(!ignore_matches("*.log", "out.log.gz"));
}

#[test]
fn a_pattern_with_slash_matches_the_whole_path() {
    assert!(ignore_matches("docs/notes.txt", "docs/notes.txt"));
    assert!(!ignore_matches("docs/notes.txt", "sub/docs/notes.txt"));
    assert!(!ignore_matches("docs/notes.txt", "docs/notes.txt/more"));
    assert!(ignore_matches("src/*.rs", "src/main.rs"));
}

#[test]
fn star_and_question_mark_do_not_cross_a_slash() {
    assert!(!ignore_matches("src/*.rs", "src/a/main.rs"));
    assert!(ignore_matches("src/?.rs", "src/a.rs"));
    assert!(!ignore_matches("src/?.rs", "src/ab.rs"));
    assert!(!ignore_matches("a?b", "a/b"));
    assert!(ignore_matches("*", "anything"));
}

#[test]
fn a_folder_pattern_matches_the_folder_and_everything_under_it() {
    assert!(ignore_matches("target/", "target"));
    assert!(ignore_matches("target/", "target/debug/app"));
    assert!(ignore_matches("target/", "crates/x/target/debug/app"));
    assert!(!ignore_matches("target/", "targets/app"));
    assert!(ignore_matches("docs/old/", "docs/old/a.md"));
    assert!(!ignore_matches("docs/old/", "sub/docs/old/a.md"));
    assert!(!ignore_matches("docs/old/", "docs/older/a.md"));
    assert!(ignore_matches("build*/", "build-x/out.o"));
}
