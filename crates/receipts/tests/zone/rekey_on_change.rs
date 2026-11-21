use tempfile::tempdir;
use crate::git_support::{check, commit, git, init, key, write, CHECK};

#[test]
fn committed_covered_file_edit_rekeys() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(CHECK); let before = key(dir.path(), &c);
    write(dir.path(), "src/main.txt", "changed\n"); commit(dir.path(), "covered edit");
    assert_ne!(before, key(dir.path(), &c));
}

#[test]
fn changed_command_rekeys() {
    let dir = tempdir().unwrap(); init(dir.path());
    assert_ne!(key(dir.path(), &check(CHECK)), key(dir.path(), &check(&CHECK.replace("cargo test", "cargo test --release"))));
}

#[test]
fn changed_declared_environment_rekeys() {
    let dir = tempdir().unwrap(); init(dir.path());
    assert_ne!(key(dir.path(), &check(CHECK)), key(dir.path(), &check(&CHECK.replace("one", "two"))));
}

#[test]
fn committed_outside_cover_edit_does_not_rekey() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(CHECK); let before = key(dir.path(), &c);
    write(dir.path(), "other/outside.txt", "changed\n"); commit(dir.path(), "outside edit");
    assert_eq!(before, key(dir.path(), &c));
}

#[test]
fn committed_shared_receipt_does_not_rekey_whole_repository() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(&CHECK.replace("covers = [\"src\"]\n", "")); let before = key(dir.path(), &c);
    write(dir.path(), "validation/tensile/unit/new.json", "new receipt"); commit(dir.path(), "new receipt");
    assert_eq!(before, key(dir.path(), &c));
}

#[test]
fn new_commit_with_the_same_covered_code_does_not_rekey() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(CHECK); let before = key(dir.path(), &c);
    git(dir.path(), &["commit", "--allow-empty", "-m", "nothing covered changed"]);
    assert_eq!(before, key(dir.path(), &c));
}

#[test]
fn committed_ignored_file_edit_does_not_rekey() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(CHECK); let before = key(dir.path(), &c);
    write(dir.path(), "src/ignored.txt", "changed\n"); commit(dir.path(), "ignored edit");
    assert_eq!(before, key(dir.path(), &c));
}
