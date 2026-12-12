use checks::{Check, Cover, Kind};
use receipts::Verdict;
use runners::{run_check, run_shared_builds, RunOptions, Watch};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Workspace(PathBuf);

impl Workspace {
    fn new(packages: &[(&str, &str)]) -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "jin-shared-build-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("repo")).unwrap();
        fs::create_dir(dir.join("scratch")).unwrap();
        let workspace = Self(dir);
        assert!(Command::new("git").args(["init", "-q"]).current_dir(workspace.root()).status().unwrap().success());
        workspace.write(".gitignore", "target/\nCargo.lock\n");
        workspace.write("jin.toml", "");
        let members = packages.iter().map(|(name, _)| format!("\"{name}\"")).collect::<Vec<_>>().join(", ");
        workspace.write("Cargo.toml", &format!("[workspace]\nresolver = \"2\"\nmembers = [{members}]\n"));
        for (name, source) in packages {
            workspace.write(&format!("{name}/Cargo.toml"), &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"));
            workspace.write(&format!("{name}/src/lib.rs"), source);
        }
        workspace
    }

    fn root(&self) -> PathBuf {
        self.0.join("repo")
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn check(&self, id: &str, words: &[&str]) -> Check {
        let mut check = Check::new(id.into(), "jin.toml".into(), words.iter().map(|s| (*s).into()).collect(), Kind::Test, Cover::Repository);
        check.runner = Some("cargo".into());
        check.env.insert("CARGO_TARGET_DIR".into(), self.root().join("target").to_str().unwrap().into());
        check.env.insert("CARGO_NET_OFFLINE".into(), "true".into());
        check.idle_secs = 600;
        check.limit_secs = Some(600);
        check
    }

    fn run(&self, check: &Check, watch: &Watch) -> runners::CheckRun {
        run_check(check, &self.root(), &self.0.join(format!("{}.log", check.id)), &self.0.join("scratch"), watch, &RunOptions::default())
    }

    fn assert_not_compiled(&self, id: &str) {
        let log = fs::read_to_string(self.0.join(format!("{id}.log"))).unwrap();
        assert!(!log.lines().any(|line| line.trim_start().starts_with("Compiling ")), "{id}: {log}");
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn watch() -> Watch {
    Watch { tick: Duration::from_millis(100), kill_grace: Duration::from_secs(1), alive_every: None, pass_through: false }
}

fn has_pair(words: &[String], first: &str, second: &str) -> bool {
    words.windows(2).any(|pair| pair[0] == first && pair[1] == second)
}

const PASS: &str = "#[test] fn passes() { assert_eq!(1, 1); }\n";

#[test]
fn shared_build_reuses_two_package_builds_without_changing_covered_hash() {
    let workspace = Workspace::new(&[("a", PASS), ("b", PASS)]);
    let checks = [workspace.check("a-id", &["cargo", "test", "-p", "a"]), workspace.check("b-id", &["cargo", "test", "-p", "b"])];
    let before: Vec<_> = checks.iter().map(|check| runners::cover::read_covered_code(check, &workspace.root()).unwrap().hash).collect();
    let watch = watch();
    let builds = run_shared_builds(&checks, &workspace.root(), &watch, &|_| workspace.0.join("build.log"));
    assert_eq!(builds.len(), 1);
    assert_eq!(builds[0].checks, ["a-id", "b-id"]);
    assert!(builds[0].built);
    assert_eq!(builds[0].words.first().map(String::as_str), Some("cargo"));
    assert!(builds[0].words.iter().any(|word| word == "--no-run"));
    assert!(has_pair(&builds[0].words, "-p", "a"));
    assert!(has_pair(&builds[0].words, "-p", "b"));
    for (check, hash) in checks.iter().zip(before) {
        let run = workspace.run(check, &watch);
        assert_eq!(run.outcome.verdict, Verdict::Proven, "{}: {:?}", check.id, run.outcome);
        assert_eq!(run.code_before.as_deref(), Some(hash.as_str()));
        workspace.assert_not_compiled(&check.id);
    }
}

#[test]
fn failed_shared_build_leaves_each_check_to_its_own_verdict() {
    let workspace = Workspace::new(&[("a", PASS), ("b", "pub fn f() -> u32 { \"x\" }\n")]);
    let checks = [workspace.check("a-id", &["cargo", "test", "-p", "a"]), workspace.check("b-id", &["cargo", "test", "-p", "b"])];
    let watch = watch();
    let builds = run_shared_builds(&checks, &workspace.root(), &watch, &|_| workspace.0.join("build.log"));
    assert_eq!(builds.len(), 1);
    assert_eq!(builds[0].checks, ["a-id", "b-id"]);
    assert!(!builds[0].built);
    for (check, expected) in checks.iter().zip([Verdict::Proven, Verdict::Failed]) {
        let run = workspace.run(check, &watch);
        assert_eq!(run.outcome.verdict, expected, "{}: {:?}", check.id, run.outcome);
    }
}

#[test]
fn shared_build_unions_lib_and_literal_wildcard_integration_targets() {
    let workspace = Workspace::new(&[("a", PASS)]);
    workspace.write("a/tests/it.rs", PASS);
    let checks = [workspace.check("lib-id", &["cargo", "test", "--lib"]), workspace.check("it-id", &["cargo", "test", "--test", "*"])];
    let watch = watch();
    let builds = run_shared_builds(&checks, &workspace.root(), &watch, &|_| workspace.0.join("build.log"));
    assert_eq!(builds.len(), 1);
    assert_eq!(builds[0].checks, ["lib-id", "it-id"]);
    assert!(builds[0].built);
    assert!(builds[0].words.iter().any(|word| word == "--lib"));
    assert!(has_pair(&builds[0].words, "--test", "*"));
    for check in &checks {
        let run = workspace.run(check, &watch);
        assert_eq!(run.outcome.verdict, Verdict::Proven, "{}: {:?}", check.id, run.outcome);
        workspace.assert_not_compiled(&check.id);
    }
}
