// codechi:test zit
use super::Context;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn unresolved(state: &Path) -> Context {
    let top = Path::new("/no-such-top/jin");
    let tracked = BTreeSet::new();
    Context {
        repo: cjin_repo::Repo { top: top.into(), id: Some("test".into()) },
        config: Default::default(),
        failed: Default::default(),
        evaluator: super::RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
            top, cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked,
        )),
        tracked,
        left_out: BTreeSet::new(),
        state_folder: state.into(),
        name: Some("test".into()),
        state: Some(state.join("test")),
        tools: None,
    }
}

pub(crate) fn git_context(top: &Path, state: &Path) -> (Context, String) {
    let git = |args: &[&str]| std::process::Command::new("git").current_dir(top).args(args).output().unwrap();
    assert!(git(&["init", "-q"]).status.success());
    assert!(git(&["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-q", "--allow-empty", "-m", "initial"]).status.success());
    let output = git(&["rev-parse", "HEAD"]);
    assert!(output.status.success());
    let commit = String::from_utf8(output.stdout).unwrap().trim().to_string();
    let mut ctx = unresolved(state);
    ctx.repo.top = top.into();
    ctx.evaluator = super::RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
        top, cjin_tree::CommitTree::from_paths(ctx.tracked.iter()), &ctx.tracked,
    ));
    (ctx, commit)
}

fn head_object(top: &Path) -> PathBuf {
    let git = |args: &[&str]| std::process::Command::new("git").current_dir(top).args(args).output().unwrap();
    assert!(git(&["branch", "fixture-base"]).status.success());
    assert!(git(&["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-q", "--allow-empty", "-m", "head"]).status.success());
    let output = git(&["rev-parse", "HEAD"]);
    assert!(output.status.success());
    let sha = String::from_utf8(output.stdout).unwrap().trim().to_string();
    top.join(".git/objects").join(&sha[..2]).join(&sha[2..])
}

pub(crate) fn corrupt_head(top: &Path) {
    let git = |args: &[&str]| std::process::Command::new("git").current_dir(top).args(args).output().unwrap();
    let object = head_object(top);
    let mut permissions = std::fs::metadata(&object).unwrap().permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(0o600);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    std::fs::set_permissions(&object, permissions).unwrap();
    std::fs::write(object, b"corrupt").unwrap();
    assert_eq!(git(&["rev-parse", "--verify", "--quiet", "--end-of-options", "HEAD^{commit}"]).status.code(), Some(128));
    assert!(git(&["rev-parse", "--verify", "--end-of-options", "fixture-base^{commit}"]).status.success());
}

pub(crate) fn missing_head(top: &Path) {
    let git = |args: &[&str]| std::process::Command::new("git").current_dir(top).args(args).output().unwrap();
    std::fs::remove_file(head_object(top)).unwrap();
    assert_eq!(git(&["rev-parse", "--verify", "--quiet", "--end-of-options", "HEAD^{commit}"]).status.code(), Some(1));
    assert!(git(&["rev-parse", "--verify", "--end-of-options", "fixture-base^{commit}"]).status.success());
}

pub(crate) fn watch_calls(ctx: &Context) -> rusqlite::Connection {
    let name = ctx.name.as_deref().expect("fixture repository has a commit");
    let id = ctx.repo.id.as_deref().expect("fixture repository has a commit");
    let db = cjin_store_db::open_store(&ctx.state_folder, name, id, ccsrv_db::OpenMode::Write).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&ctx.state_folder, name)).unwrap();
    sql.execute_batch("CREATE TABLE test_started_calls (kind TEXT, head TEXT); CREATE TRIGGER test_capture_call AFTER INSERT ON calls BEGIN INSERT INTO test_started_calls VALUES (new.kind, new.head); END;").unwrap();
    sql
}

pub(crate) fn unresolved_fault() -> String {
    let error = Path::new("/no-such-top/jin").canonicalize().unwrap_err();
    format!("4:/no-such-top/jin: {error}\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path")
}
