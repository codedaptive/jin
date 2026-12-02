use super::is_check_file::is_check_file;

#[test]
fn the_top_check_file() {
    assert!(is_check_file("jin.toml"));
}

#[test]
fn a_nested_check_file() {
    assert!(is_check_file("crates/x/jin.toml"));
}

#[test]
fn a_longer_name_is_not_one() {
    assert!(!is_check_file("xjin.toml"));
    assert!(!is_check_file("a/xjin.toml"));
    assert!(!is_check_file("jin.toml.bak"));
}

#[test]
fn case_counts() {
    assert!(!is_check_file("Jin.toml"));
    assert!(!is_check_file("JIN.TOML"));
}

#[test]
fn a_folder_named_like_it_is_not_one() {
    assert!(!is_check_file("jin.toml/notes.txt"));
}
