use crate::resolve_path::resolve_path;
use crate::value_error::ValueError;

fn ok(dir: &str, rel: &str, may_leave: bool) -> String {
    resolve_path(dir, rel, may_leave, 0).unwrap()
}

#[test]
fn a_path_in_a_root_file_is_the_path_itself() {
    assert_eq!(ok(".", "search/tests", false), "search/tests");
}

#[test]
fn a_path_is_relative_to_the_file_folder() {
    assert_eq!(ok("crates/x", "tests/fixtures", false), "crates/x/tests/fixtures");
}

#[test]
fn trailing_slashes_and_dots_are_dropped() {
    assert_eq!(ok(".", "search/", false), "search");
    assert_eq!(ok("crates/x", "./a/./b/", false), "crates/x/a/b");
    assert_eq!(ok(".", "a//b", false), "a/b");
}

#[test]
fn dot_dot_folds_into_the_folder_above() {
    assert_eq!(ok("crates/x", "../y/src", false), "crates/y/src");
    assert_eq!(ok("crates/x", "a/../b", false), "crates/x/b");
}

#[test]
fn the_repository_root_is_a_dot() {
    assert_eq!(ok(".", ".", false), ".");
    assert_eq!(ok("crates/x", "../..", false), ".");
    assert_eq!(ok(".", "./", false), ".");
}

#[test]
fn an_absolute_path_is_an_error_at_the_value() {
    assert_eq!(
        resolve_path(".", "/etc/x", false, 42),
        Err(ValueError {
            at: 42,
            what: "the path is absolute".to_string(),
            fix: "write it relative to the file's folder".to_string(),
        })
    );
}

#[test]
fn a_path_above_the_root_is_an_error_at_the_value() {
    let leaves = ValueError {
        at: 7,
        what: "the path leaves the repository".to_string(),
        fix: "name a path inside the repository, or list it in outside".to_string(),
    };
    assert_eq!(resolve_path(".", "../sibling", false, 7), Err(leaves.clone()));
    assert_eq!(resolve_path("crates/x", "../../../a", false, 7), Err(leaves.clone()));
    // Coming back down after leaving does not make it inside: it went above the root on the way.
    assert_eq!(resolve_path(".", "../req/src", false, 7), Err(leaves));
}

#[test]
fn outside_may_leave_the_repository() {
    assert_eq!(ok(".", "../sibling", true), "../sibling");
    assert_eq!(ok("crates/x", "../../../sibling/./a/", true), "../sibling/a");
    assert_eq!(ok(".", "../../a/../b", true), "../../b");
}

#[test]
fn outside_may_be_absolute_and_is_normalised() {
    assert_eq!(ok("crates/x", "/opt/sdk/./bin/../lib/", true), "/opt/sdk/lib");
    assert_eq!(ok(".", "/", true), "/");
    assert_eq!(ok(".", "/../a", true), "/a");
}

#[test]
fn outside_inside_the_repository_resolves_like_any_path() {
    assert_eq!(ok("crates/x", "target/out", true), "crates/x/target/out");
}
