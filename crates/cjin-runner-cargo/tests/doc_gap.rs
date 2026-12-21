// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_tracer::{Traced, Tracer};
use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}, process::Command, sync::Mutex, time::{Duration, Instant}};
use store_memory::Memory;

struct Gap {
    persistent: bool,
    builds: Mutex<Vec<(PathBuf, bool)>>,
}

impl Tracer for Gap {
    fn trace(&self, program: &str, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration) -> Traced {
        let mut result = cjin_tracer_procio::Procio.trace(program, args, cwd, keep, env, limit);
        if !args.starts_with(&["test".into(), "--doc".into(), "--message-format=json".into()]) { return result; }
        let target = PathBuf::from(&env.iter().find(|(key, _)| key == "CARGO_TARGET_DIR").unwrap().1);
        let scratch = target.components().any(|part| part.as_os_str().to_string_lossy().starts_with("cargo-doc-"));
        let mut rewritten = false;
        if !scratch || self.persistent {
            result.output = result.output.lines().map(|line| {
                let Ok(mut message) = serde_json::from_str::<serde_json::Value>(line) else { return line.to_owned() };
                if !rewritten && message["reason"] == "compiler-artifact" && message["target"]["name"] == "one" {
                    message["fresh"] = true.into();
                    message["jin_fixture_gap"] = 1.into();
                    rewritten = true;
                    return message.to_string();
                }
                line.to_owned()
            }).collect::<Vec<_>>().join("\n");
        }
        self.builds.lock().unwrap().push((target, rewritten));
        result
    }
}

fn git(top: &Path, args: &[&str]) -> String {
    let output = Command::new("git").arg("-C").arg(top).args(args)
        .env("GIT_AUTHOR_NAME", "Fixture").env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture").env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if [".cjin-lock", ".cjin-holder", ".cjin-origin"].contains(&name.as_ref()) { continue; }
            if path.is_dir() { visit(root, &path, files); }
            else { files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(&path).unwrap()); }
        }
    }
    let mut files = BTreeMap::new();
    visit(root, root, &mut files);
    files
}

fn workspace_cache(state: &Path) -> PathBuf {
    let entries: Vec<_> = fs::read_dir(state.join("cargo-cache")).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(entries.len(), 1);
    entries[0].clone()
}

#[test]
fn a_doc_gap_closed_by_the_rebuild_leaves_the_cache_unchanged() {
    doc_gap(false)
}

#[test]
fn a_doc_gap_left_after_the_rebuild_keeps_the_result_for_every_tracked_file() {
    doc_gap(true)
}

fn doc_gap(persistent: bool) {
    {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path().canonicalize().unwrap().join("repo");
        let state = dir.path().join("state");
        fs::create_dir_all(top.join("one/src")).unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::create_dir_all(&state).unwrap();
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
        fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one']\nresolver='2'\n").unwrap();
        fs::write(top.join("one/Cargo.toml"), "[package]\nname='one'\nversion='0.1.0'\nedition='2021'\n").unwrap();
        fs::write(top.join("one/src/lib.rs"), "/// ```\n/// assert_eq!(one::value(), 1);\n/// ```\npub fn value() -> u32 { 1 }\n#[test] fn works() { assert_eq!(value(), 1); }\n").unwrap();
        git(&top, &["init", "-q"]);
        git(&top, &["add", "."]);
        git(&top, &["commit", "-qm", "fixture"]);
        let sha = git(&top, &["rev-parse", "HEAD"]);
        let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into()], program: None }], ..Default::default() };
        let evaluator = Evaluator::new(&top);
        let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "one/Cargo.toml", "one/src/lib.rs"].into_iter().map(str::to_owned).collect();
        let store = Memory::default();
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &cjin_tracer_procio::Procio, tracked: &tracked, events: None };
        let seed = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.clone()));
        seed.prebuild_cargo(&["one".into()], Instant::now() + Duration::from_secs(3600));
        seed.finish_builds();
        drop(seed);
        let cache = workspace_cache(&state).join(&sha);
        let before = tree(&cache);
        assert!(!before.is_empty());
        let tracer = Gap { persistent, builds: Mutex::new(Vec::new()) };
        let ctx = Execution { tracer: &tracer, ..ctx };
        let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.clone()));
        let listing = runner.list(&cjin_runner::ListingCall {
            runner: &config.runners[0],
            root: "one",
            end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
        }).unwrap();
        let cases: Vec<_> = listing.tests.iter().map(|id| TestCase::parse(id, &config.runners[0]).unwrap()).collect();
        let doc = cases.iter().find(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "doc")).unwrap();
        let harness = cases.iter().find(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind != "doc")).unwrap();
        let listing_notes = runner.notes();
        assert_eq!(listing_notes.iter().any(|note| note.contains(&doc.id) && note.contains("inputs not known")), persistent, "{listing_notes:?}");
        let run = runner.run(doc).unwrap_or_else(|error| panic!("persistent={persistent}: {error:?}"));
        assert_eq!(run.outcome, "pass", "persistent={persistent}: {}", run.why);
        let notes = runner.notes();
        assert_eq!(notes.iter().any(|note| note.contains(&doc.id) && note.contains("results cover every tracked file")), persistent, "{notes:?}");
        if persistent {
            let members = &run.group.as_ref().unwrap().2;
            for file in &tracked { assert!(members.iter().any(|row| &row.name == file), "missing {file}: {members:?}"); }
        }
        let harness_run = runner.run(harness).unwrap();
        assert_eq!(harness_run.outcome, "pass", "{}", harness_run.why);
        assert!(runner.notes().iter().all(|note| !note.contains("was gone")));
        runner.finish_builds();
        assert_eq!(tree(&cache), before, "persistent={persistent}");
        let builds = tracer.builds.lock().unwrap();
        assert_eq!(builds.len(), 2, "persistent={persistent}: {builds:?}");
        assert!(!builds[0].0.components().any(|part| part.as_os_str().to_string_lossy().starts_with("cargo-doc-")));
        assert!(builds[1].0.parent().unwrap() == state && builds[1].0.file_name().unwrap().to_string_lossy().starts_with("cargo-doc-"));
        assert_eq!((builds[0].1, builds[1].1), (true, persistent));
    }
}
