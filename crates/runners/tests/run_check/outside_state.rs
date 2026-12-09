use super::support::{check, require_jj, TempDir};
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

fn outside_folder(dir: &TempDir, entry: &str) -> InputState {
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec![entry.into()];
    let state = outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    assert!(matches!(state, InputState::Folder { .. }), "expected Folder, got {state:?}");
    state
}

#[test]
fn outside_state_file_content_changes_with_same_size_and_mtime() {
    let dir = TempDir::new();
    let file = dir.outside("file");
    fs::write(&file, "aaaa").unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../file".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let before = read();
    assert!(matches!(before, InputState::File { .. }));
    let metadata = fs::metadata(&file).unwrap();
    let modified = metadata.modified().unwrap();
    fs::write(&file, "bbbb").unwrap();
    fs::OpenOptions::new().write(true).open(&file).unwrap().set_modified(modified).unwrap();
    let after_metadata = fs::metadata(&file).unwrap();
    assert_eq!(metadata.len(), after_metadata.len());
    assert_eq!(modified, after_metadata.modified().unwrap());
    assert_ne!(before, read(), "file content edit did not change the state");
}

#[test]
fn outside_state_folder_file_content_changes_with_same_size_and_mtime() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.outside("folder/sub")).unwrap();
    let file = dir.outside("folder/sub/data");
    fs::write(&file, "aaaa").unwrap();
    let before = outside_folder(&dir, "../folder");
    let metadata = fs::metadata(&file).unwrap();
    let modified = metadata.modified().unwrap();
    fs::write(&file, "bbbb").unwrap();
    fs::OpenOptions::new().write(true).open(&file).unwrap().set_modified(modified).unwrap();
    let after_metadata = fs::metadata(&file).unwrap();
    assert_eq!(metadata.len(), after_metadata.len());
    assert_eq!(modified, after_metadata.modified().unwrap());
    assert_ne!(before, outside_folder(&dir, "../folder"), "folder file content edit did not change the state");
}

fn nested_checkout(dir: &TempDir, committed: bool) -> std::path::PathBuf {
    let nested = dir.outside("ext/nested");
    fs::create_dir_all(&nested).unwrap();
    git(&nested, &["init", "-q"]);
    fs::write(nested.join("tracked"), "before").unwrap();
    if committed {
        commit(&nested);
    }
    nested
}

#[test]
fn outside_state_committed_checkout_inside_folder() {
    let dir = TempDir::new();
    let nested = nested_checkout(&dir, true);
    fs::write(dir.outside("ext/top.txt"), "before").unwrap();
    let read = || outside_folder(&dir, "../ext");
    let before = read();
    assert_eq!(before, read(), "unchanged folder produced a different digest");
    fs::write(nested.join(".git/info/exclude"), "# internal change\n").unwrap();
    assert_eq!(before, read(), "git internal change changed the digest");
    fs::write(nested.join("tracked"), "after").unwrap();
    let dirty = read();
    assert_ne!(before, dirty, "tracked edit did not change the digest");
    commit(&nested);
    let committed = read();
    assert_ne!(dirty, committed, "commit did not change the digest");
    assert_ne!(before, committed, "commit read as the clean state before the edit");
    fs::write(dir.outside("ext/top.txt"), "after").unwrap();
    assert_ne!(committed, read(), "plain file edit did not change the digest");
}

#[test]
fn outside_state_unborn_checkout_inside_folder() {
    let dir = TempDir::new();
    let nested = nested_checkout(&dir, false);
    let before = outside_folder(&dir, "../ext");
    fs::write(nested.join("tracked"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "unborn checkout edit did not change the digest");
}

#[test]
fn outside_state_inner_repository_inside_folder() {
    let dir = TempDir::new();
    let nested = nested_checkout(&dir, true);
    let inner = nested.join("inner");
    fs::create_dir(&inner).unwrap();
    git(&inner, &["init", "-q"]);
    fs::write(inner.join("tracked"), "inner").unwrap();
    commit(&inner);
    let before = outside_folder(&dir, "../ext");
    fs::remove_dir_all(&inner).unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "inner repository removal did not change the digest");
}

#[test]
fn outside_state_bare_repository_inside_folder() {
    let dir = TempDir::new();
    let mirror = dir.outside("ext/mirror.git");
    fs::create_dir_all(&mirror).unwrap();
    git(&mirror, &["init", "--bare", "-q"]);
    let read = || outside_folder(&dir, "../ext");
    let before = read();
    assert_eq!(before, read(), "unchanged bare repository produced a different digest");
    fs::write(mirror.join("description"), "changed description").unwrap();
    assert_eq!(before, read(), "bare repository internals changed the digest");
    let scratch = dir.outside("scratch");
    git(&dir.outside(""), &["clone", "-q", mirror.to_str().unwrap(), "scratch"]);
    fs::write(scratch.join("tracked"), "pushed").unwrap();
    commit(&scratch);
    let head = git(&mirror, &["symbolic-ref", "HEAD"]);
    git(&scratch, &["push", "-q", "origin", &format!("HEAD:{head}")]);
    assert_ne!(before, read(), "a commit pushed to the bare repository did not change the digest");
}

fn jj_workspace(dir: &TempDir, path: &str) -> std::path::PathBuf {
    let workspace = dir.outside(path);
    let store = workspace.join(".jj/repo/store/git");
    fs::create_dir_all(&store).unwrap();
    git(&store, &["init", "--bare", "-q"]);
    fs::create_dir_all(workspace.join(".jj/working_copy")).unwrap();
    fs::write(workspace.join(".jj/working_copy/tree_state"), "before").unwrap();
    fs::write(workspace.join("src.txt"), "source").unwrap();
    workspace
}

#[test]
fn outside_state_jj_file_inside_folder() {
    let dir = TempDir::new();
    fs::create_dir(dir.outside("ext")).unwrap();
    fs::write(dir.outside("ext/.jj"), "before").unwrap();
    fs::write(dir.outside("ext/kept.txt"), "before").unwrap();
    let before = outside_folder(&dir, "../ext");
    fs::write(dir.outside("ext/.jj"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "jj file edit changed the digest");
    fs::write(dir.outside("ext/kept.txt"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "file beside jj no longer counts");
}

#[cfg(unix)]
#[test]
fn outside_state_jj_link_inside_folder() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new();
    fs::create_dir(dir.outside("ext")).unwrap();
    fs::write(dir.outside("ext/target.txt"), "target").unwrap();
    fs::write(dir.outside("ext/kept.txt"), "before").unwrap();
    symlink("target.txt", dir.outside("ext/.jj")).unwrap();
    let before = outside_folder(&dir, "../ext");
    fs::remove_file(dir.outside("ext/.jj")).unwrap();
    symlink("kept.txt", dir.outside("ext/.jj")).unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "jj link retarget changed the digest");
    fs::write(dir.outside("ext/kept.txt"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "file beside jj link no longer counts");
}

#[test]
fn outside_state_declared_jj_file() {
    let dir = TempDir::new();
    fs::create_dir(dir.outside("ws")).unwrap();
    fs::write(dir.outside("ws/.jj"), "before").unwrap();
    fs::create_dir(dir.outside("empty")).unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../ws/.jj".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let empty = outside_folder(&dir, "../empty");
    assert_eq!(read(), empty, "declared jj file state differs from an empty folder");
    fs::write(dir.outside("ws/.jj"), "after").unwrap();
    assert_eq!(read(), empty, "declared jj file edit changed the empty folder state");
}

#[cfg(unix)]
#[test]
fn outside_state_declared_jj_link() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new();
    fs::create_dir(dir.outside("ws")).unwrap();
    fs::write(dir.outside("ws/kept.txt"), "before").unwrap();
    symlink("kept.txt", dir.outside("ws/.jj")).unwrap();
    fs::create_dir(dir.outside("empty")).unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../ws/.jj".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let empty = outside_folder(&dir, "../empty");
    assert_eq!(read(), empty, "declared jj link state differs from an empty folder");
    fs::write(dir.outside("ws/kept.txt"), "after").unwrap();
    assert_eq!(read(), empty, "declared jj link target edit changed the empty folder state");
}

#[test]
fn outside_state_jj_file_inside_jj_workspace() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ext/ws");
    fs::create_dir(workspace.join("sub")).unwrap();
    fs::write(workspace.join("sub/.jj"), "before").unwrap();
    fs::write(workspace.join("sub/kept.txt"), "before").unwrap();
    let before = outside_folder(&dir, "../ext");
    fs::write(workspace.join("sub/.jj"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "nested jj file edit changed the digest");
    fs::write(workspace.join("sub/kept.txt"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "file beside nested jj file no longer counts");
}

#[test]
fn outside_state_declared_jj_folder() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    let before = outside_folder(&dir, "../ws/.jj");
    fs::write(workspace.join(".jj/working_copy/tree_state"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ws/.jj"), "declared jj tree state changed the digest");
    fs::create_dir_all(workspace.join(".jj/repo/op_store/operations")).unwrap();
    fs::write(workspace.join(".jj/repo/op_store/operations/abc"), "operation").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ws/.jj"), "declared jj operation changed the digest");
    fs::create_dir(dir.outside("empty")).unwrap();
    assert_eq!(before, outside_folder(&dir, "../empty"), "declared jj digest differs from an empty folder");
}

#[test]
fn outside_state_declared_path_under_jj() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    fs::create_dir(dir.outside("empty")).unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../ws/.jj/working_copy".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let empty = outside_folder(&dir, "../empty");
    assert_eq!(read(), empty, "declared path under jj differs from an empty folder");
    fs::write(workspace.join(".jj/working_copy/tree_state"), "after").unwrap();
    assert_eq!(read(), empty, "declared path under jj changed after tree state edit");
}

#[cfg(unix)]
#[test]
fn outside_state_declared_link_to_jj_folder() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    symlink("ws/.jj", dir.outside("jjlink")).unwrap();
    fs::create_dir(dir.outside("empty")).unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../jjlink".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let empty = outside_folder(&dir, "../empty");
    assert_eq!(read(), empty, "declared link to jj folder differs from an empty folder");
    fs::write(workspace.join(".jj/working_copy/tree_state"), "after").unwrap();
    assert_eq!(read(), empty, "declared link to jj folder changed after tree state edit");
}

#[cfg(unix)]
#[test]
fn outside_state_declared_link_to_file_in_jj() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    symlink("ws/.jj/working_copy/tree_state", dir.outside("jjfile")).unwrap();
    fs::create_dir(dir.outside("empty")).unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../jjfile".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let empty = outside_folder(&dir, "../empty");
    assert_eq!(read(), empty, "declared link to file in jj differs from an empty folder");
    fs::write(workspace.join(".jj/working_copy/tree_state"), "after").unwrap();
    assert_eq!(read(), empty, "declared link to file in jj changed after tree state edit");
}

#[test]
fn outside_state_declared_path_through_jj_and_back() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    let mut check = check(Kind::Command, None, &["true"]);
    check.outside = vec!["../ws/.jj/../src.txt".into()];
    let read = || outside_state(&check, &dir.path("")).unwrap().remove(0).state;
    let before = read();
    fs::write(workspace.join("src.txt"), "after").unwrap();
    assert_ne!(before, read(), "declared path through jj and back did not track the source edit");
}

#[test]
fn outside_state_jj_workspace_source_inside_folder() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ext/ws");
    let before = outside_folder(&dir, "../ext");
    fs::write(workspace.join("src.txt"), "changed source").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "jj workspace source edit did not change the digest");
}

#[test]
fn outside_state_jj_workspace_operation_inside_folder() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ext/ws");
    let before = outside_folder(&dir, "../ext");
    fs::create_dir_all(workspace.join(".jj/repo/op_store/operations")).unwrap();
    fs::write(workspace.join(".jj/repo/op_store/operations/abc"), "operation").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "jj operation changed the digest");
}

#[test]
fn outside_state_jj_workspace_store_head_inside_folder() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ext/ws");
    let store = workspace.join(".jj/repo/store/git");
    let before = outside_folder(&dir, "../ext");
    git(&dir.outside(""), &["clone", "-q", store.to_str().unwrap(), "clone"]);
    let clone = dir.outside("clone");
    fs::write(clone.join("tracked"), "pushed").unwrap();
    commit(&clone);
    let head = git(&store, &["symbolic-ref", "HEAD"]);
    git(&clone, &["push", "-q", "origin", &format!("HEAD:{head}")]);
    assert_eq!(before, outside_folder(&dir, "../ext"), "jj store HEAD changed the digest");
}

#[test]
fn outside_state_jj_workspace_tree_state_inside_folder() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ext/ws");
    let before = outside_folder(&dir, "../ext");
    fs::write(workspace.join(".jj/working_copy/tree_state"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "jj working copy state changed the digest");
}

#[test]
fn outside_state_jj_workspace_nested_jj_inside_folder() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ext/ws");
    fs::create_dir_all(workspace.join("sub/.jj/working_copy")).unwrap();
    fs::write(workspace.join("sub/.jj/working_copy/tree_state"), "before").unwrap();
    fs::write(workspace.join("sub/kept.txt"), "kept").unwrap();
    let before = outside_folder(&dir, "../ext");
    fs::write(workspace.join("sub/.jj/working_copy/tree_state"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "nested jj state changed the digest");
    fs::write(workspace.join("sub/kept.txt"), "edited").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "a file beside a nested jj no longer counts");
}

#[test]
fn outside_state_jj_workspace_declared_source() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    let before = outside_folder(&dir, "../ws");
    fs::write(workspace.join("src.txt"), "changed source").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ws"), "declared jj workspace source edit did not change the digest");
}

#[test]
fn outside_state_jj_workspace_declared_operation() {
    let dir = TempDir::new();
    let workspace = jj_workspace(&dir, "ws");
    let before = outside_folder(&dir, "../ws");
    fs::create_dir_all(workspace.join(".jj/repo/op_store/operations")).unwrap();
    fs::write(workspace.join(".jj/repo/op_store/operations/abc"), "operation").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ws"), "declared jj workspace operation changed the digest");
}

#[test]
fn outside_state_jj_workspace_nested_checkout() {
    let dir = TempDir::new();
    let nested = jj_workspace(&dir, "ws").join("sub");
    fs::create_dir(&nested).unwrap();
    git(&nested, &["init", "-q"]);
    fs::write(nested.join("tracked"), "before").unwrap();
    commit(&nested);
    let read = || outside_folder(&dir, "../ws");
    let before = read();
    assert_eq!(before, read(), "unchanged jj workspace produced a different digest");
    fs::write(nested.join(".git/info/exclude"), "# internal change\n").unwrap();
    assert_eq!(before, read(), "nested checkout git internal change changed the digest");
    fs::write(nested.join("tracked"), "after").unwrap();
    let dirty = read();
    assert_ne!(before, dirty, "nested checkout tracked edit did not change the digest");
    commit(&nested);
    let committed = read();
    assert_ne!(dirty, committed, "nested checkout commit did not change the digest");
    assert_ne!(before, committed, "nested checkout commit read as the clean state before the edit");
}

#[test]
fn outside_state_jj_workspace_nested_bare_store() {
    let dir = TempDir::new();
    let mirror = jj_workspace(&dir, "ws").join("mirror.git");
    fs::create_dir(&mirror).unwrap();
    git(&mirror, &["init", "--bare", "-q"]);
    let read = || outside_folder(&dir, "../ws");
    let before = read();
    fs::write(mirror.join("description"), "changed description").unwrap();
    assert_eq!(before, read(), "nested bare repository internals changed the digest");
    let scratch = dir.outside("scratch");
    git(&dir.outside(""), &["clone", "-q", mirror.to_str().unwrap(), "scratch"]);
    fs::write(scratch.join("tracked"), "pushed").unwrap();
    commit(&scratch);
    let head = git(&mirror, &["symbolic-ref", "HEAD"]);
    git(&scratch, &["push", "-q", "origin", &format!("HEAD:{head}")]);
    assert_ne!(before, read(), "a commit pushed to the nested bare repository did not change the digest");
}

const JJ_CONFIG: [&str; 6] = [
    "--config", "user.name=t",
    "--config", "user.email=t@example.invalid",
    "--config", "snapshot.auto-track=all()",
];

fn jj(dir: &Path, args: &[&str]) {
    let output = Command::new("jj").args(JJ_CONFIG).args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "jj {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

fn real_jj_workspace(dir: &TempDir) -> std::path::PathBuf {
    require_jj();
    let workspace = dir.outside("ws");
    fs::create_dir(&workspace).unwrap();
    jj(&workspace, &["git", "init", "--no-colocate"]);
    assert!(workspace.join(".jj").is_dir() && !workspace.join(".git").exists());
    workspace
}

#[test]
fn outside_state_jj_workspace_checkout_under_ignored_folder() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    fs::write(workspace.join(".gitignore"), "vendor/\n").unwrap();
    jj(&workspace, &["st"]);
    let vendor = workspace.join("vendor");
    fs::create_dir(&vendor).unwrap();
    git(&vendor, &["init", "-q"]);
    fs::write(vendor.join("first.txt"), "first").unwrap();
    commit(&vendor);
    let before = outside_folder(&dir, "../ws");
    fs::write(vendor.join("second.txt"), "second").unwrap();
    commit(&vendor);
    assert_eq!(before, outside_folder(&dir, "../ws"), "ignored checkout commit changed the digest");
}

#[test]
fn outside_state_jj_workspace_checkout_not_ignored() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    let vendor = workspace.join("vendor");
    fs::create_dir(&vendor).unwrap();
    git(&vendor, &["init", "-q"]);
    fs::write(vendor.join("first.txt"), "first").unwrap();
    commit(&vendor);
    let before = outside_folder(&dir, "../ws");
    fs::write(vendor.join("second.txt"), "second").unwrap();
    commit(&vendor);
    assert_ne!(before, outside_folder(&dir, "../ws"), "non-ignored checkout commit did not change the digest");
}

#[test]
fn outside_state_jj_workspace_held_file_under_ignored_git_folder() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    let vendor = workspace.join("vendor");
    fs::create_dir(&vendor).unwrap();
    fs::write(vendor.join("kept.txt"), "before").unwrap();
    jj(&workspace, &["st"]);
    fs::write(workspace.join(".gitignore"), "vendor/\n").unwrap();
    jj(&workspace, &["st"]);
    jj(&workspace, &["file", "show", "-r", "@", "vendor/kept.txt"]);
    git(&vendor, &["init", "-q"]);
    fs::write(vendor.join("other.txt"), "other").unwrap();
    commit(&vendor);
    let before = outside_folder(&dir, "../ws");
    fs::write(vendor.join("third.txt"), "third").unwrap();
    commit(&vendor);
    assert_eq!(before, outside_folder(&dir, "../ws"), "ignored checkout commit with a held file changed the digest");
    fs::write(vendor.join("kept.txt"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ws"), "held file edit under ignored checkout did not change the digest");
}

#[test]
fn outside_state_jj_ignored_untracked_edit() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    fs::write(workspace.join(".gitignore"), "build/\n").unwrap();
    jj(&workspace, &["st"]);
    fs::create_dir(workspace.join("build")).unwrap();
    fs::write(workspace.join("build/out.bin"), "before").unwrap();
    let before = outside_folder(&dir, "../ws");
    fs::write(workspace.join("build/out.bin"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ws"), "ignored untracked edit changed the digest");
}

#[test]
fn outside_state_jj_nonignored_edit() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    fs::write(workspace.join("source.txt"), "before").unwrap();
    jj(&workspace, &["st"]);
    let before = outside_folder(&dir, "../ws");
    fs::write(workspace.join("source.txt"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ws"), "non-ignored edit did not change the digest");
}

#[test]
fn outside_state_jj_ignored_tracked_edit() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    fs::write(workspace.join("kept out.txt"), "before").unwrap();
    jj(&workspace, &["st"]);
    fs::write(workspace.join(".gitignore"), "kept out.txt\n").unwrap();
    jj(&workspace, &["st"]);
    let before = outside_folder(&dir, "../ws");
    fs::write(workspace.join("kept out.txt"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ws"), "ignored tracked edit did not change the digest");
}

/// A real jj workspace read in a child whose PATH is an empty folder, so jj is really missing there.
#[test]
fn outside_state_jj_unavailable_counts_ignored_edit() {
    let dir = TempDir::new();
    let workspace = real_jj_workspace(&dir);
    fs::write(workspace.join(".gitignore"), "build/\n").unwrap();
    jj(&workspace, &["st"]);
    fs::create_dir(workspace.join("build")).unwrap();
    fs::write(workspace.join("build/out.bin"), "before").unwrap();
    fs::create_dir(dir.outside("empty-path")).unwrap();
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "outside_state::jj_gone_counts_ignored_edit", "--nocapture", "--test-threads=1"])
        .env("PATH", dir.outside("empty-path"))
        .env("JIN_JJ_GONE_ROOT", &dir.0)
        .output()
        .unwrap();
    let shown = format!("{}\n{}", String::from_utf8_lossy(&child.stdout), String::from_utf8_lossy(&child.stderr));
    assert!(child.status.success() && String::from_utf8_lossy(&child.stdout).contains("1 passed"), "{shown}");
}

#[test]
#[ignore = "helper, not a test: outside_state_jj_unavailable_counts_ignored_edit starts it with JIN_JJ_GONE_ROOT set"]
fn jj_gone_counts_ignored_edit() {
    let Some(root) = std::env::var_os("JIN_JJ_GONE_ROOT") else { return };
    assert!(procio::which("jj").is_none(), "jj must be off this child's PATH");
    // The parent owns the folder and removes it; this child never drops it, not even on a panic.
    let dir = std::mem::ManuallyDrop::new(TempDir(std::path::PathBuf::from(root)));
    let before = outside_folder(&dir, "../ws");
    fs::write(dir.outside("ws/build/out.bin"), "after").unwrap();
    // Without jj the ignore list cannot be checked against `@`, so the ignored edit counts.
    assert_ne!(before, outside_folder(&dir, "../ws"), "a jj workspace jj cannot read ignored an edit");
}

fn colocated_workspace(dir: &TempDir) -> std::path::PathBuf {
    let workspace = dir.outside("ext/colo");
    fs::create_dir_all(&workspace).unwrap();
    git(&workspace, &["init", "-q"]);
    fs::write(workspace.join("tracked"), "before").unwrap();
    commit(&workspace);
    fs::write(workspace.join(".git/info/exclude"), ".jj/\n").unwrap();
    fs::create_dir(workspace.join(".jj")).unwrap();
    fs::write(workspace.join(".jj/state"), "before").unwrap();
    workspace
}

#[test]
fn outside_state_colocated_workspace_tracked_edit_inside_folder() {
    let dir = TempDir::new();
    let workspace = colocated_workspace(&dir);
    let before = outside_folder(&dir, "../ext");
    fs::write(workspace.join("tracked"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "colocated tracked edit did not change the digest");
}

#[test]
fn outside_state_colocated_workspace_jj_edit_inside_folder() {
    let dir = TempDir::new();
    let workspace = colocated_workspace(&dir);
    let before = outside_folder(&dir, "../ext");
    fs::write(workspace.join(".jj/state"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "colocated jj state changed the digest");
}

#[test]
fn outside_state_jj_beside_rejected_git_inside_folder() {
    let dir = TempDir::new();
    let odd = dir.outside("ext/odd");
    fs::create_dir_all(odd.join(".git")).unwrap();
    fs::create_dir(odd.join(".jj")).unwrap();
    fs::write(odd.join(".jj/state"), "before").unwrap();
    fs::write(odd.join("kept.txt"), "kept").unwrap();
    let before = outside_folder(&dir, "../ext");
    fs::write(odd.join(".jj/state"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "jj state beside a rejected .git changed the digest");
    fs::write(odd.join("kept.txt"), "edited").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "a file beside a rejected .git no longer counts");
}

#[test]
fn outside_state_ignored_output_inside_folder() {
    let dir = TempDir::new();
    let nested = nested_checkout(&dir, false);
    fs::write(nested.join(".gitignore"), "build/\n").unwrap();
    commit(&nested);
    fs::create_dir(nested.join("build")).unwrap();
    fs::write(nested.join("build/out.bin"), "before").unwrap();
    let before = outside_folder(&dir, "../ext");
    fs::write(nested.join("build/out.bin"), "after").unwrap();
    assert_eq!(before, outside_folder(&dir, "../ext"), "ignored build output changed the digest");
}

#[test]
fn outside_state_checkout_with_store_shaped_files_tracks_edits() {
    let dir = TempDir::new();
    let odd = dir.outside("ext/odd");
    fs::create_dir_all(odd.join("objects")).unwrap();
    fs::create_dir(odd.join("refs")).unwrap();
    git(&odd, &["init", "-q"]);
    fs::write(odd.join("HEAD"), "not a ref").unwrap();
    fs::write(odd.join("objects/x"), "object").unwrap();
    fs::write(odd.join("refs/x"), "ref").unwrap();
    fs::write(odd.join("tracked"), "before").unwrap();
    commit(&odd);
    let before = outside_folder(&dir, "../ext");
    fs::write(odd.join("tracked"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../ext"), "checkout tracked edit did not change the digest");
}

#[test]
fn outside_state_store_lookalike_inside_outer_repository_tracks_files() {
    let dir = TempDir::new();
    let outer = dir.outside("outer");
    fs::create_dir(&outer).unwrap();
    git(&outer, &["init", "-q"]);
    fs::write(outer.join("tracked"), "outer").unwrap();
    commit(&outer);
    let fake = outer.join("ext/fake");
    fs::create_dir_all(fake.join("objects")).unwrap();
    fs::create_dir(fake.join("refs")).unwrap();
    fs::write(fake.join("HEAD"), "not a ref").unwrap();
    fs::write(fake.join("objects/x"), "before").unwrap();
    fs::write(fake.join("refs/x"), "ref").unwrap();
    let before = outside_folder(&dir, "../outer/ext");
    fs::write(fake.join("objects/x"), "after").unwrap();
    assert_ne!(before, outside_folder(&dir, "../outer/ext"), "lookalike file edit did not change the digest");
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
