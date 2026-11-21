use super::missing_tool::missing_tool;
use super::reader::Reader;

fn names(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn all_found_is_none() {
    assert_eq!(missing_tool(&names(&["jq", "git"]), Reader::Cargo, "cargo", |_| true), None);
}

#[test]
fn the_first_missing_declared_tool_is_named() {
    let found = |tool: &str| tool != "jq" && tool != "yq";
    assert_eq!(missing_tool(&names(&["git", "jq", "yq"]), Reader::Command, "make", found), Some("jq".to_string()));
}

#[test]
fn declared_tools_come_before_the_runner_and_the_program() {
    let found = |tool: &str| tool == "git";
    assert_eq!(missing_tool(&names(&["git", "jq"]), Reader::Cargo, "make", found), Some("jq".to_string()));
}

#[test]
fn the_cargo_reader_needs_cargo_before_the_program() {
    let found = |tool: &str| tool == "jq";
    assert_eq!(missing_tool(&names(&["jq"]), Reader::Cargo, "nextest", found), Some("cargo".to_string()));
}

#[test]
fn other_readers_do_not_need_cargo() {
    let found = |tool: &str| tool != "cargo";
    assert_eq!(missing_tool(&[], Reader::Junit, "/repo/gradlew", found), None);
    assert_eq!(missing_tool(&[], Reader::Command, "make", found), None);
}

#[test]
fn a_missing_program_is_named() {
    let found = |tool: &str| tool != "/repo/sub/run.sh";
    assert_eq!(missing_tool(&[], Reader::Command, "/repo/sub/run.sh", found), Some("/repo/sub/run.sh".to_string()));
}
