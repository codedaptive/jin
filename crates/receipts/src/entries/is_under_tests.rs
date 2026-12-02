use super::is_under;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn none_lists_everything() {
    assert!(is_under("anything/at/all.rs", None));
}

#[test]
fn a_folder_lists_what_is_inside_it_only() {
    let under = list(&["src"]);
    assert!(is_under("src/a.rs", Some(&under)));
    assert!(is_under("src/deep/b.rs", Some(&under)));
    assert!(!is_under("srcx/a.rs", Some(&under)));
    assert!(!is_under("other/src/a.rs", Some(&under)));
}

#[test]
fn a_prefix_equal_to_the_path_lists_it() {
    let under = list(&["Cargo.toml"]);
    assert!(is_under("Cargo.toml", Some(&under)));
    assert!(!is_under("Cargo.toml.bak", Some(&under)));
}

#[test]
fn dot_lists_the_whole_repository() {
    assert!(is_under("x/y.rs", Some(&list(&["src", "."]))));
}

#[test]
fn a_trailing_slash_on_a_prefix_is_ignored() {
    let under = list(&["src/"]);
    assert!(is_under("src/a.rs", Some(&under)));
    assert!(is_under("src", Some(&under)));
    assert!(!is_under("srcx", Some(&under)));
}

#[test]
fn any_of_several_prefixes_lists() {
    let under = list(&["docs", "src"]);
    assert!(is_under("src/a.rs", Some(&under)));
    assert!(is_under("docs/a.md", Some(&under)));
    assert!(!is_under("tests/a.rs", Some(&under)));
}

#[test]
fn an_empty_list_lists_nothing() {
    assert!(!is_under("src/a.rs", Some(&[])));
}
