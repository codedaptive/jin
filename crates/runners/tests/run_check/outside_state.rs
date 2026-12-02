use super::support::{check, TempDir};
use checks::Kind;
use runners::{outside_state, InputState};
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().into()
}

fn commit(dir: &Path) -> String {
    git(dir, &["add", "."]);
    git(dir, &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "change"]);
    git(dir, &["rev-parse", "HEAD"])
}

#[test]
fn outside_state_tracks_declared_inputs() {
    let dir = TempDir::new();
    fs::write(dir.outside("file"), "before").unwrap();
    fs::create_dir_all(dir.outside("folder/validation")).unwrap();
    fs::write(dir.outside("folder/jin.toml"), "before").unwrap();
    fs::write(dir.outside("folder/validation/jin"), "before").unwrap();
    fs::create_dir(dir.outside("checkout")).unwrap();
    let checkout = dir.outside("checkout");
    git(&checkout, &["init", "-q"]);
    fs::write(checkout.join("tracked"), "before").unwrap();
    let first_commit = commit(&checkout);
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = ["../file", "../folder", "../checkout", "../missing"].map(str::to_owned).into();
    let read = || outside_state(&check, &dir.path("")).unwrap();
    let before = read();
    assert_eq!(before, read());
    assert_eq!(before.iter().map(|item| item.entry.as_str()).collect::<Vec<_>>(), check.outside.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(matches!(&before[0].state, InputState::File { .. }));
    assert!(matches!(&before[1].state, InputState::Folder { .. }));
    assert!(matches!(&before[2].state, InputState::Checkout { commit, .. } if commit == &first_commit));
    assert_eq!(before[3].state, InputState::Absent);

    fs::write(dir.outside("file"), "after").unwrap();
    let file_changed = read();
    assert_ne!(before[0].state, file_changed[0].state);
    assert_eq!(&before[1..], &file_changed[1..]);
    fs::write(dir.outside("folder/jin.toml"), "after").unwrap();
    let folder_changed = read();
    assert!(matches!(&folder_changed[1].state, InputState::Folder { .. }));
    assert_ne!(file_changed[1].state, folder_changed[1].state);
    fs::write(dir.outside("folder/validation/jin"), "after").unwrap();
    let validation_changed = read();
    assert_ne!(folder_changed[1].state, validation_changed[1].state);

    fs::write(checkout.join("tracked"), "committed").unwrap();
    let next_commit = commit(&checkout);
    let committed = read();
    assert_ne!(first_commit, next_commit);
    assert!(matches!(&committed[2].state, InputState::Checkout { commit, .. } if commit == &next_commit));
    fs::write(checkout.join("untracked"), "new").unwrap();
    let dirty = read();
    match (&committed[2].state, &dirty[2].state) {
        (InputState::Checkout { commit: a, changes_digest: x }, InputState::Checkout { commit: b, changes_digest: y }) => {
            assert_eq!(a, b);
            assert_ne!(x, y);
        }
        other => panic!("expected checkout states: {other:?}"),
    }
    fs::remove_file(dir.outside("file")).unwrap();
    assert_eq!(read()[0].state, InputState::Absent);
}

#[cfg(unix)]
#[test]
fn outside_state_follows_declared_links_and_reports_unreadable() {
    use std::os::unix::fs::{symlink, PermissionsExt};

    let dir = TempDir::new();
    fs::write(dir.outside("target"), "hello").unwrap();
    symlink("target", dir.outside("link")).unwrap();
    symlink("missing", dir.outside("dangling")).unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = ["../link", "../target", "../dangling"].map(str::to_owned).into();
    let states = outside_state(&check, &dir.path("")).unwrap();
    assert!(matches!(states[0].state, InputState::File { .. }));
    assert_eq!(states[0].state, states[1].state);
    assert_eq!(states[2].state, InputState::Absent);

    fs::set_permissions(dir.outside("target"), fs::Permissions::from_mode(0o000)).unwrap();
    let result = outside_state(&check, &dir.path(""));
    fs::set_permissions(dir.outside("target"), fs::Permissions::from_mode(0o600)).unwrap();
    assert!(result.unwrap_err().contains("../link"));
}
