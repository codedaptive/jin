use checks::{read_checks, Check, CheckFile};

use super::check_cover_paths;

fn check(fields: &str) -> Check {
    let text = format!("[[check]]\nid = \"a\"\n{fields}");
    let read = read_checks(&[CheckFile { path: "tensile.toml".into(), text }], &|_| true);
    assert_eq!(read.problems, Vec::new());
    read.checks.into_iter().next().unwrap()
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn the_whole_repository_lists_everything() {
    let check = check("run = \"cargo test\"\n");
    assert_eq!(check_cover_paths(&check, &strings(&["pin"])), None);
}

#[test]
fn a_package_lists_everything() {
    let check = check("run = \"cargo test\"\ncovers = \"package\"\npackage = \"store\"\n");
    assert_eq!(check_cover_paths(&check, &[]), None);
}

#[test]
fn a_covers_list_holding_dot_lists_everything() {
    let check = check("run = \"cargo test\"\ncovers = [\"src\", \".\"]\n");
    assert_eq!(check_cover_paths(&check, &[]), None);
}

#[test]
fn a_covers_list_alone_gives_its_paths_sorted() {
    let check = check("run = \"cargo test\"\ncovers = [\"src/\", \"lib/\"]\n");
    assert_eq!(check_cover_paths(&check, &[]), Some(strings(&["lib", "src"])));
}

#[test]
fn covers_also_starts_and_pinning_are_listed_together_sorted_and_unique() {
    let check = check(
        "run = \"tools/check.sh\"\nkind = \"command\"\ncovers = [\"src/\", \"lib/\"]\nalso = [\"fixtures/\", \"src/\"]\n",
    );
    let got = check_cover_paths(&check, &strings(&["Cargo.lock", "lib"]));
    assert_eq!(got, Some(strings(&["Cargo.lock", "fixtures", "lib", "src", "tools/check.sh"])));
}
