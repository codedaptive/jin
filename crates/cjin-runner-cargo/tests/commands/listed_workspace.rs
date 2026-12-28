// codechi:test zit
use super::*;
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

fn member_of_other_listed_workspace(root: &str) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    for folder in ["w/a/src", "w/b/src"] {
        fs::create_dir_all(top.join(folder)).unwrap();
    }
    fs::write(top.join("Cargo.toml"), "[package]\nname='top'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("w/Cargo.toml"), "[workspace]\nmembers=['a','b']\n").unwrap();
    for name in ["a", "b"] {
        fs::write(top.join(format!("w/{name}/Cargo.toml")), format!("[package]\nname='{name}'\nversion='0.1.0'\n")).unwrap();
        fs::write(top.join(format!("w/{name}/src/main.rs")), "fn main() {}\n").unwrap();
    }
    let top_meta = json!({"workspace_root":top, "target_directory":dir.join("top-target"),
        "workspace_members":["top-id"], "packages":[{"id":"top-id", "name":"top",
        "manifest_path":top.join("Cargo.toml"), "targets":[]}], "resolve":{"nodes":[]}});
    let w_meta = json!({"workspace_root":top.join("w"), "target_directory":dir.join("w-target"),
        "workspace_members":["a-id", "b-id"], "packages":[
            {"id":"a-id", "name":"a", "manifest_path":top.join("w/a/Cargo.toml"), "targets":[]},
            {"id":"b-id", "name":"b", "manifest_path":top.join("w/b/Cargo.toml"),
             "targets":[{"name":"b", "kind":["bin"], "src_path":top.join("w/b/src/main.rs")}]}],
        "resolve":{"nodes":[]}});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
case "$*" in
  *"{}/w/"*) echo '{w_meta}' ;;
  *) echo '{top_meta}' ;;
esac"#, top.display()));
    tracer_fake::settle(&dir, None);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(),
        roots: vec![root.into(), "w/a".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    store.learn_program("r:w/a/test/suite::one", "w/b/bin/b").unwrap();
    let tracer = tracer_fake::Fake::new((0..4).map(|_| Traced { code: Some(0), ..Default::default() }));
    let tracked = ["Cargo.toml", "w/Cargo.toml", "w/a/Cargo.toml", "w/b/Cargo.toml",
        "w/a/src/main.rs", "w/b/src/main.rs"].map(String::from).into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:w/a/test/suite::one", &config.runners[0]).unwrap();
    runner.prebuild_selected(&[(case, Vec::new())], 1).unwrap();
    let mut calls: Vec<String> = fs::read_to_string(top.join("calls")).unwrap_or_default().lines().map(str::to_owned).collect();
    calls.extend(tracer.calls.lock().unwrap().iter().filter(|call| call.program == top.join("cargo").as_os_str()).map(|call| call.args.join(" ")));
    let expected = format!("--manifest-path {} -p b-id --bins", top.join("w/a/Cargo.toml").display());
    assert!(calls.iter().any(|line| line.starts_with("build ") && line.contains(&expected)), "expected {expected}; got {calls:?}");
    for forbidden in [top.join("w/b/Cargo.toml"), top.join("w/Cargo.toml")] {
        let manifest = format!("--manifest-path {}", forbidden.display());
        assert!(calls.iter().all(|line| !line.contains(&manifest)), "{calls:?}");
    }
}

#[test]
fn unlisted_member_of_listed_package_workspace_builds_from_root() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("pkg/sub/src")).unwrap();
    fs::write(top.join("pkg/Cargo.toml"), "[package]\nname='pkg'\nversion='0.1.0'\n[workspace]\nmembers=['sub']\n").unwrap();
    fs::write(top.join("pkg/sub/Cargo.toml"), "[package]\nname='sub'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("pkg/sub/src/main.rs"), "fn main() {}\n").unwrap();
    let meta = json!({"workspace_root":top.join("pkg"), "target_directory":dir.join("target"),
        "workspace_members":["pkg-id", "sub-id"], "packages":[
            {"id":"pkg-id", "name":"pkg", "manifest_path":top.join("pkg/Cargo.toml"), "targets":[]},
            {"id":"sub-id", "name":"sub", "manifest_path":top.join("pkg/sub/Cargo.toml"),
             "targets":[{"name":"sub", "kind":["bin"], "src_path":top.join("pkg/sub/src/main.rs")}]}],
        "resolve":{"nodes":[]}});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\necho '{meta}'"));
    tracer_fake::settle(&dir, None);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(),
        roots: vec!["pkg".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    store.learn_program("r:pkg/test/suite::one", "pkg/sub/bin/sub").unwrap();
    let tracer = tracer_fake::Fake::new((0..4).map(|_| Traced { code: Some(0), ..Default::default() }));
    let tracked = ["pkg/Cargo.toml", "pkg/sub/Cargo.toml", "pkg/sub/src/main.rs"].map(String::from).into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:pkg/test/suite::one", &config.runners[0]).unwrap();
    runner.prebuild_selected(&[(case, Vec::new())], 1).unwrap();
    let mut calls: Vec<String> = fs::read_to_string(top.join("calls")).unwrap_or_default().lines().map(str::to_owned).collect();
    calls.extend(tracer.calls.lock().unwrap().iter().filter(|call| call.program == top.join("cargo").as_os_str()).map(|call| call.args.join(" ")));
    let expected = format!("--manifest-path {} -p sub-id --bins", top.join("pkg/Cargo.toml").display());
    assert!(calls.iter().any(|line| line.starts_with("build ") && line.contains(&expected)), "expected {expected}; got {calls:?}");
    let forbidden = format!("--manifest-path {}", top.join("pkg/sub/Cargo.toml").display());
    assert!(calls.iter().all(|line| !line.contains(&forbidden)), "{calls:?}");
}

macro_rules! rows {
    ($($name:ident: $root:expr),+ $(,)?) => { $(#[test] fn $name() { member_of_other_listed_workspace($root); })+ };
}

rows! {
    empty_root_does_not_claim_another_workspace: "",
    dot_root_does_not_claim_another_workspace: ".",
}
