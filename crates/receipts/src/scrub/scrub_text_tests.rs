use std::path::PathBuf;

use super::{scrub_text, ScrubContext};

fn ctx() -> ScrubContext {
    ScrubContext {
        repo_root: PathBuf::from("/work/repo"),
        host_name: "buildbox-7".into(),
        env_values: vec!["s3cr3tvalue".into(), "short".into()],
    }
}

#[test]
fn a_path_under_the_repository_is_written_from_its_top() {
    assert_eq!(scrub_text("at /work/repo/src/a.rs:3", &ctx()), "at src/a.rs:3");
}

#[test]
fn a_repository_root_given_with_a_trailing_slash_works_the_same() {
    let ctx = ScrubContext { repo_root: PathBuf::from("/work/repo/"), ..ctx() };
    assert_eq!(scrub_text("/work/repo/src/a.rs", &ctx), "src/a.rs");
}

#[test]
fn a_home_folder_path_becomes_path() {
    assert_eq!(scrub_text("see /Users/someone/x for more", &ctx()), "see [path] for more");
}

#[test]
fn tilde_and_drive_paths_become_path() {
    assert_eq!(scrub_text("~/notes.txt", &ctx()), "[path]");
    assert_eq!(scrub_text("C:\\Users\\me\\x.txt failed", &ctx()), "[path] failed");
}

#[test]
fn a_path_in_quotes_and_brackets_keeps_them() {
    assert_eq!(scrub_text("open(\"/etc/hosts\") failed", &ctx()), "open(\"[path]\") failed");
}

#[test]
fn a_sibling_folder_sharing_the_root_name_is_outside_the_repository() {
    assert_eq!(scrub_text("/work/repox/y", &ctx()), "[path]");
}

#[test]
fn the_root_inside_another_path_is_not_the_repository() {
    assert_eq!(scrub_text("/other/work/repo/x", &ctx()), "[path]");
}

#[test]
fn relative_paths_and_a_spaced_slash_are_kept() {
    assert_eq!(scrub_text("src/a/b.rs and 4 / 2", &ctx()), "src/a/b.rs and 4 / 2");
}

#[test]
fn the_host_name_becomes_host() {
    assert_eq!(scrub_text("ran on buildbox-7 today", &ctx()), "ran on [host] today");
}

#[test]
fn an_empty_host_name_replaces_nothing() {
    let ctx = ScrubContext { host_name: String::new(), ..ctx() };
    assert_eq!(scrub_text("plain text", &ctx), "plain text");
}

#[test]
fn an_env_value_of_eight_or_more_chars_becomes_env_and_a_shorter_one_is_kept() {
    assert_eq!(scrub_text("value s3cr3tvalue here, short too", &ctx()), "value [env] here, short too");
}

#[test]
fn an_env_value_of_exactly_eight_chars_is_replaced_and_seven_kept() {
    let ctx = ScrubContext { env_values: vec!["abcdefgh".into(), "zyxwvut".into()], ..ctx() };
    assert_eq!(scrub_text("abcdefgh zyxwvut", &ctx), "[env] zyxwvut");
}

#[test]
fn a_longer_env_value_is_replaced_whole_before_one_inside_it() {
    let ctx = ScrubContext { env_values: vec!["abcdefgh".into(), "abcdefgh-ijkl".into()], ..ctx() };
    assert_eq!(scrub_text("x abcdefgh-ijkl y", &ctx), "x [env] y");
}

#[test]
fn secrets_are_removed_after_the_rest() {
    assert_eq!(scrub_text("token=abc on buildbox-7", &ctx()), "token=[removed] on [host]");
}
