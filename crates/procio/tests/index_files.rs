#![cfg(unix)]

use procio::{git_cmd, index_files, run, GitError, IndexEntry, WorkTreeState};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let name = format!(
            "tensile-procio-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn git(repo: &Path, args: &[&str]) -> String {
    let config = ["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false"];
    let mut cmd = git_cmd(repo, config.iter().chain(args.iter()).map(|arg| (*arg).into()).collect());
    cmd.env.push(("GIT_CONFIG_NOSYSTEM".into(), "1".into()));
    cmd.env.push(("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()));
    let output = run(&cmd).unwrap();
    assert_eq!(output.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn index_files_outside_a_repository_is_not_a_repository() {
    let dir = TempDir::new();
    let result = index_files(&dir.0);
    assert!(matches!(&result, Err(GitError::NotARepository { repo }) if repo == &dir.0), "got {result:?}");
}

#[test]
fn index_files_lists_every_index_path_with_its_work_tree_state() {
    let repo = TempDir::new();
    git(&repo.0, &["init", "-q"]);
    fs::create_dir(repo.path("in")).unwrap();
    fs::create_dir(repo.path("out")).unwrap();
    for name in ["in/a.txt", "out/b.txt", "gone.txt"] {
        fs::write(repo.path(name), "tracked\n").unwrap();
    }
    git(&repo.0, &["add", "--", "in/a.txt", "out/b.txt", "gone.txt"]);
    git(&repo.0, &["commit", "-q", "-m", "initial"]);
    git(&repo.0, &["sparse-checkout", "set", "--cone", "in"]);
    fs::remove_file(repo.path("gone.txt")).unwrap();

    let tags = git(&repo.0, &["ls-files", "-t"]);
    assert!(tags.lines().any(|line| line == "S out/b.txt"), "{tags}");

    for directory in [&repo.0, &repo.path("in")] {
        let mut entries = index_files(directory).unwrap();
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(
            entries,
            vec![
                IndexEntry { path: "gone.txt".into(), state: WorkTreeState::Missing },
                IndexEntry { path: "in/a.txt".into(), state: WorkTreeState::CheckedOut },
                IndexEntry { path: "out/b.txt".into(), state: WorkTreeState::SkipWorktree },
            ],
            "directory: {}",
            directory.display()
        );
    }
}
