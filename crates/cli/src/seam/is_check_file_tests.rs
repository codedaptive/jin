use super::is_check_file::is_check_file;

#[test]
fn the_top_check_file() {
    assert!(is_check_file("tensile.toml"));
}

#[test]
fn a_nested_check_file() {
    assert!(is_check_file("crates/x/tensile.toml"));
}

#[test]
fn a_longer_name_is_not_one() {
    assert!(!is_check_file("xtensile.toml"));
    assert!(!is_check_file("a/xtensile.toml"));
    assert!(!is_check_file("tensile.toml.bak"));
}

#[test]
fn case_counts() {
    assert!(!is_check_file("Tensile.toml"));
    assert!(!is_check_file("TENSILE.TOML"));
}

#[test]
fn a_folder_named_like_it_is_not_one() {
    assert!(!is_check_file("tensile.toml/notes.txt"));
}
