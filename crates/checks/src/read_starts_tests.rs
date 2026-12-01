use crate::read_starts::read_starts;

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn always(_: &str) -> bool {
    true
}

#[test]
fn a_script_in_the_repository_is_started() {
    assert_eq!(read_starts(&words(&["scripts/itest.sh", "-v"]), ".", &always), Some("scripts/itest.sh".to_string()));
}

#[test]
fn the_script_is_resolved_from_the_file_folder_before_asking_the_repository() {
    let in_repo = |p: &str| p == "crates/x/run.sh";
    assert_eq!(read_starts(&words(&["./run.sh"]), "crates/x", &in_repo), Some("crates/x/run.sh".to_string()));
    assert_eq!(read_starts(&words(&["./run.sh"]), ".", &in_repo), None);
}

#[test]
fn a_program_without_a_slash_starts_no_repository_file() {
    assert_eq!(read_starts(&words(&["cargo", "test"]), ".", &always), None);
}

#[test]
fn a_path_the_repository_does_not_have_is_not_started() {
    assert_eq!(read_starts(&words(&["bin/tool"]), ".", &|_| false), None);
}

#[test]
fn a_path_that_leaves_the_repository_or_is_absolute_is_not_started_and_not_an_error() {
    assert_eq!(read_starts(&words(&["../../out.sh"]), "crates", &always), None);
    assert_eq!(read_starts(&words(&["/usr/bin/env", "x"]), ".", &always), None);
}

#[test]
fn a_start_that_is_never_covered_is_not_started() {
    assert_eq!(read_starts(&words(&["validation/jin/x.sh"]), ".", &always), None);
    assert_eq!(read_starts(&words(&[".jin/x.sh"]), ".", &always), None);
    assert_eq!(read_starts(&words(&["crates/x/jin.toml"]), ".", &always), None);
    assert_eq!(read_starts(&words(&["./jin.toml"]), ".", &always), None);
}
