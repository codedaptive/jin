use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const CHECK: &str = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\n";

pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub(super) fn fixture() -> Self {
        let repo = Self::repo();
        repo.write("jin.toml", CHECK);
        repo.write("src/a.txt", "one\n");
        repo.add("jin.toml");
        repo.add("src/a.txt");
        repo
    }

    pub(super) fn run(&self, args: &[&str]) -> (u8, String, String) {
        let args = args.iter().map(|arg| (*arg).into()).collect::<Vec<_>>();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let moot = crate::moot::MootEnv::default();
        let code =
            crate::run_main_env(
                &args,
                &crate::seam::Wired,
                &self.0,
                None,
                None,
                None,
                None,
                0,
                &moot,
                &mut out,
                &mut err,
            );
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    pub(crate) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!(
            "jin-checks-zit-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub(crate) fn git(&self, args: &[&str]) -> procio::Output {
        procio::run(&procio::Cmd {
            args: args.iter().map(|s| (*s).into()).collect(),
            cwd: Some(self.0.clone()),
            env: vec![
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                ("HOME".into(), self.0.clone().into_os_string()),
                ("GIT_CONFIG_GLOBAL".into(), self.0.join("no-global-config").into_os_string()),
            ],
            env_remove: vec!["GIT_DIR".into(), "GIT_WORK_TREE".into(), "GIT_INDEX_FILE".into()],
            ..procio::Cmd::new("git")
        }).unwrap()
    }

    pub(crate) fn repo() -> Self {
        let repo = Self::new();
        let output = repo.git(&["init", "-q"]);
        assert_eq!(output.code, Some(0), "{:?}", output);
        repo
    }

    /// A repository holding one committed file, `crates/a/src/lib.rs`, and its commit: the build id's tests' start.
    pub(crate) fn committed_crate() -> (Self, String) {
        let repo = Self::repo();
        repo.write("crates/a/src/lib.rs", "one\n");
        repo.commit("c");
        let head = repo.head();
        (repo, head)
    }

    pub(crate) fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub(crate) fn add(&self, path: &str) {
        let output = self.git(&["add", "--", path]);
        assert_eq!(output.code, Some(0), "{:?}", output);
    }

    pub(super) fn commit(&self, msg: &str) {
        let output = self.git(&["add", "-A"]);
        assert_eq!(output.code, Some(0), "{output:?}");
        let output = self.git(&[
            "-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", msg,
        ]);
        assert_eq!(output.code, Some(0), "{output:?}");
    }

    pub(super) fn head(&self) -> String {
        let output = self.git(&["rev-parse", "HEAD"]);
        assert_eq!(output.code, Some(0), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

