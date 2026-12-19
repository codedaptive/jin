// codechi:test rit
//! Cargo names a package's binary but never the stale example, release build or out copy.
use super::*;
use cjin_runner::RunError;
use cjin_tracer::Traced;
use store_memory::Memory;

pub(super) fn report(path: &Path) -> Traced {
    Traced { reads: [path.into()].into(), ..Default::default() }
}

pub(super) fn local(result: Result<cjin_runner::TestRun, RunError>, reason: &str) {
    assert!(matches!(&result, Err(RunError::Pending { tree_changed: false, fault: None, message, .. })
        if message.contains(reason)), "{result:?}");
}

/// Each package has its own workspace. The second target is outside the tree, behind a symlink.
pub(super) fn workspace(top: &Path, name: &str, target: &Path) -> (String, Traced) {
    let root = top.join(name);
    let manifest = root.join("Cargo.toml");
    let debug = target.join("debug");
    let suite = debug.join(format!("suite-{name}"));
    let bin = debug.join("the-program");
    let program = json!({"name":"the-program","kind":["bin"],"src_path":root.join("main.rs")});
    let demo = json!({"name":"demo","kind":["example"],"src_path":root.join("examples/demo.rs")});
    let harness = json!({"name":"suite","kind":["test"]});
    fs::create_dir_all(root.join("examples")).unwrap();
    fs::write(&manifest, "[workspace]\n").unwrap();
    fs::write(root.join("main.rs"), "source").unwrap();
    fs::write(root.join("examples/demo.rs"), "example").unwrap();
    for file in [&suite, &bin, &debug.join("examples/demo"), &debug.join("build/b/abc/out/the-program"),
        &target.join("release/the-program"), &target.join("tmp/scratch")] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "built").unwrap();
    }
    fs::write(suite.with_extension("d"), "suite: check.rs").unwrap();
    fs::write(bin.with_extension("d"), "the-program: main.rs data").unwrap();
    let meta = json!({"target_directory":target,"packages":[
        {"id":name,"name":name,"manifest_path":manifest,"targets":[harness,program,demo]}],
        "resolve":{"nodes":[{"id":name,"deps":[]}]}});
    let test = json!({"reason":"compiler-artifact","package_id":name,"profile":{"test":true},
        "manifest_path":manifest,"target":harness,"executable":suite});
    let artifact = json!({"reason":"compiler-artifact","package_id":name,"profile":{"test":false},
        "manifest_path":manifest,"target":program,"executable":bin,"filenames":[bin]});
    let output = format!("{test}\n{artifact}");
    let report = Traced { code: Some(0), output, ..Default::default() };
    (format!(r#"*"/{name}/Cargo.toml"*) echo '{meta}' ;;"#), report)
}

pub(super) fn run_fixture(check: impl FnOnce(&mut Cargo, &TestCase, &Path, &Path), reports: impl FnOnce(&Path, &Path, &Memory, &str, [&Traced; 2]) -> Vec<Traced>) {
    run_fixture_with_tracer(|runner, case, first, outside, _| check(runner, case, first, outside), reports);
}

pub(super) fn run_fixture_with_tracer(check: impl FnOnce(&mut Cargo, &TestCase, &Path, &Path, &tracer_fake::Fake), reports: impl FnOnce(&Path, &Path, &Memory, &str, [&Traced; 2]) -> Vec<Traced>) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let first = top.join("a/target");
    let outside = dir.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let alias = dir.join("alias");
    std::os::unix::fs::symlink(&outside, &alias).unwrap();
    let (a, first_build) = workspace(&top, "a", &first);
    let (b, second_build) = workspace(&top, "b", &alias);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n{a}\n{b}\n*) exit 1 ;; esac"));
    let roots = vec!["a".into(), "b".into()];
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots, program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let runs = rebuild::cached(&store, &first_build, &second_build, |unit| reports(&first, &outside, &store, unit, [&first_build, &second_build]));
    let tracer = tracer_fake::Fake::new([first_build, second_build].into_iter().chain(runs));
    let ctx = Execution {
        config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &["hidden", "sdk/include/header.h", "sdk/clang.cfg"].map(String::from).into(),
        events: None, tools: None,
    };
    let mut runner = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
    let config = &config.runners[0];
    runner.prebuild_cargo(&config.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>());
    check(&mut runner, &TestCase::parse("r:a/test/suite::one", config).unwrap(), &first, &outside, &tracer);
}

#[test]
fn unreported_examples_and_matching_out_copies_are_refused() {
    run_fixture(|runner, case, _, _| {
        for _ in 0..2 {
            local(runner.run(case), "did not attribute");
        }
    }, |_, dir, _, _, _| ["debug/examples/demo", "debug/build/b/abc/out/the-program"].map(|p| report(&dir.join(p))).into());
}

#[test]
fn stale_release_from_another_build_is_refused() {
    run_fixture(|runner, case, _, _| local(runner.run(case), "did not attribute"),
        |_, dir, _, _, _| vec![report(&dir.join("release/the-program"))]);
}

#[test]
fn each_workspace_program_is_learned_even_when_its_bytes_are_identical() {
    run_fixture(|runner, case, _, _| {
        for owner in ["a", "b"] {
            let expected = format!("{owner}/bin/the-program");
            assert!(matches!(runner.run(case), Err(RunError::Learned(names)) if names == [expected.clone()]));
        }
    }, |a, b, _, _, _| [a, b].map(|d| report(&d.join("debug/the-program"))).into());
}

#[test]
fn a_write_and_an_external_replacement_refuse_only_the_reader() {
    run_fixture(|runner, case, _, dir| {
        let bin = dir.join("debug/the-program");
        let replacement = dir.join("replacement");
        fs::write(&replacement, "built").unwrap();
        fs::rename(replacement, bin).unwrap();
        local(runner.run(case), "for writing");
        assert!(matches!(runner.run(case), Err(RunError::Pending { tree_changed: true, retry_on_change: Some(_), .. })));
    }, |_, dir, _, _, _| {
        let path = dir.join("debug/the-program");
        vec![Traced { writes: [path.clone()].into(), ..report(&path) }, report(&path)]
    });
}

#[test]
fn target_tmp_scratch_and_the_launched_copy_are_not_product_reads() {
    run_fixture(|runner, case, _, _| {
        let run = runner.run(case).unwrap();
        assert!(!run.rows.iter().any(|row| row.name.contains("scratch") || row.name.contains("suite-a")));
        local(runner.run(case), "did not attribute");
    }, |first, outside, _, _, _| {
        let copy = outside.parent().unwrap().join(format!("bin/suite-a-{}", &cjin_rows::blob_id(b"built")[..16]));
        script(&first.join("tmp/program"), "exit 0");
        let paths = [first.join("tmp/scratch"), outside.join("tmp/scratch"), copy];
        let created = paths[..2].iter().cloned().collect();
        vec![Traced { reads: paths.into(), created, ..Default::default() }, report(&first.join("tmp/program"))]
    });
}

#[test]
fn prior_scratch_and_nonexclusive_writes_are_refused() {
    run_fixture(|runner, case, _, _| {
        for _ in 0..2 { local(runner.run(case), "did not attribute"); }
    }, |first, outside, _, _, _| {
        let path = first.join("tmp/scratch");
        vec![report(&outside.join("tmp/scratch")), Traced { writes: [path.clone()].into(), ..report(&path) }]
    });
}
