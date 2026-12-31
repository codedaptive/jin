// codechi:test rit
use super::*;
use store_memory::Memory;

#[test]
fn traced_build_names_only_the_unattributed_read_and_runs() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let target = template(&dir, "a");
    let (commands, fresh) = command_fixture::workspace(&top, "a", &target);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\nclean*) exit 0 ;;\n{commands}\n*) exit 1 ;; esac"));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let link = target.join("debug/deps/the_program-0123456789abcdef");
    let dylib = target.join("debug/deps/libserde_derive-fedcba9876543210.dylib");
    fs::write(&link, "built").unwrap();
    fs::write(&dylib, "macro").unwrap();
    for (label, gap, retry, count) in [("own", false, false, 0), ("gap", true, false, 1), ("discarded", true, true, 0)] {
        let mut build = rebuild::recompiled(&fresh);
        let paths = &mut build.processes.get_mut(&2).unwrap().paths;
        paths.remove(&target.join("debug/the-program.d"));
        paths.insert(link.with_extension("d"), WT);
        paths.insert(link.clone(), WT);
        if gap { paths.insert(dylib.clone(), WT); }
        if retry {
            build.processes.remove(&1);
            build.output = format!("{}\n{}", fresh.output.lines().next().unwrap(), build.output.lines().nth(1).unwrap());
        }
        let store = Memory::default();
        let tracer = BuildTracer::new([build].into_iter()
            .chain(retry.then(|| rebuild::recompiled(&fresh))).chain([Default::default()]));
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        tracer_fake::settle(&dir, None);
        let runner = Cargo::new(ctx).with_build_reads(&store);
        runner.run(&case).unwrap();
        let gaps: Vec<_> = runner.notes().into_iter().filter(|n| n.contains("did not attribute")).collect();
        assert_eq!(gaps.len(), count, "{label}: {gaps:?}");
        let meta = runner.workspace_meta("a").unwrap();
        let built = Path::new(meta["target_directory"].as_str().unwrap());
        let [dylib, link] = [&dylib, &link].map(|file| built.join(file.strip_prefix(&target).unwrap()));
        for note in gaps {
            assert!(note.contains(dylib.to_str().unwrap()) && !note.contains(link.to_str().unwrap()), "{note}");
        }
    }
}
