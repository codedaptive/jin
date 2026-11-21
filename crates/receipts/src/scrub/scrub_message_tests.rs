use std::path::PathBuf;

use super::{scrub_message, ScrubContext};

fn ctx() -> ScrubContext {
    ScrubContext { repo_root: PathBuf::from("/work/repo"), host_name: "buildbox-7".into(), env_values: vec![] }
}

#[test]
fn a_message_of_2500_chars_is_cut_to_2000_and_marked() {
    let scrubbed = scrub_message(&"a ".repeat(1250), &ctx());
    assert_eq!(scrubbed.chars().count(), 2001);
    assert_eq!(scrubbed, format!("{}…", "a ".repeat(1000)));
}

#[test]
fn a_message_of_exactly_2000_chars_is_kept_whole() {
    let message = "a ".repeat(1000);
    assert_eq!(scrub_message(&message, &ctx()), message);
}

#[test]
fn the_cut_counts_characters_not_bytes() {
    let scrubbed = scrub_message(&"é".repeat(2500), &ctx());
    assert_eq!(scrubbed, format!("{}…", "é".repeat(2000)));
}

#[test]
fn the_message_is_scrubbed() {
    assert_eq!(scrub_message("at /Users/someone/x on buildbox-7", &ctx()), "at [path] on [host]");
}

#[test]
fn the_cut_comes_after_the_scrub() {
    // 2011 characters given; the repository prefix goes first, leaving 2000, so nothing is cut.
    let message = format!("/work/repo/{}", "b ".repeat(1000));
    assert_eq!(scrub_message(&message, &ctx()), "b ".repeat(1000));
}
