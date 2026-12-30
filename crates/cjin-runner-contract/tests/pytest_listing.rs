// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::TestCase;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use fixture::fixture;
use tracer_fake::Fake;

#[test]
fn a_missing_python_is_the_tool_missing_fault() {
    fixture("pytest", &[], |ctx| {
        let python = ctx.evaluator.top().join("absent-python").display().to_string();
        let config = cjin_cases::RunnerConfig {
            program: Some(python.clone()),
            ..ctx.config.runners[0].clone()
        };
        let error = Pytest::new(ctx).list(&config, "sample").err().expect("listing should fail");
        let ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } = error else {
            panic!("{error:?}");
        };
        let [met]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(message, met.cause);
        assert_eq!(met.cause, format!("{python}: {python} --collect-only sample: not installed"));
        assert_eq!(met.fault.reason, "tool-missing");
        assert_eq!(met.fault.slower_path, format!("{python} installed, then the same command"));
    });
}

#[test]
fn list_returns_tests_and_untracked_import_row() {
    fixture("pytest", &["sample/test_ok.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_ok.py"), "import local_helper\ndef test_ok(): assert local_helper.X == 1\n").unwrap();
        std::fs::write(top.join("sample/local_helper.py"), "X = 1\n").unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let found = Pytest::new(ctx).list(&ctx.config.runners[0], "sample").unwrap();
        assert_eq!(found.tests, ["r:sample/test_ok.py::test_ok"]);
        assert_eq!(found.rows.iter().filter(|row| row.kind == cjin_rows::WT && row.name == "sample/local_helper.py").count(), 1, "{:?}", found.rows);
    });
}

#[test]
fn list_obeys_pytest_collection_rules_for_root_and_picked_files() {
    let files = [
        ("sample/conftest.py", "collect_ignore = ['fixtures', 'test_skipme.py']\ncollect_ignore_glob = ['test_glob*.py']\n"),
        ("sample/fixtures/train.py", "import dataset_missing_xyz\n"),
        ("sample/test_skipme.py", "def test_skipme(): pass\n"),
        ("sample/build/test_b.py", "def test_b(): pass\n"),
        ("sample/test_glob1.py", "def test_glob(): pass\n"),
        ("sample/helper.py", "def test_x(): pass\n"),
        ("sample/test_ok.py", "def test_ok(): pass\n"),
    ];
    fixture("pytest", &files.map(|(path, _)| path), |ctx| {
        let top = ctx.evaluator.top();
        std::fs::create_dir(top.join("sample/fixtures")).unwrap();
        std::fs::create_dir(top.join("sample/build")).unwrap();
        for (path, text) in files {
            std::fs::write(top.join(path), text).unwrap();
        }
        tracer_fake::settle(top, Some(ctx.state));
        let runner = Pytest::new(ctx);
        let config = &ctx.config.runners[0];
        let cases: &[(&str, &[&str])] = &[
            ("sample", &["r:sample/test_ok.py::test_ok"]),
            ("sample/fixtures/train.py", &[]),
            ("sample/test_skipme.py", &[]),
            ("sample/build/test_b.py", &[]),
            ("sample/test_glob1.py", &[]),
            ("sample/helper.py", &[]),
        ];
        let mut failures = Vec::new();
        for (root, expected) in cases {
            match runner.list(config, root) {
                Ok(discovery) if discovery.tests == *expected => {}
                Ok(discovery) => failures.push(format!("{root}: expected {expected:?}, got {:?}", discovery.tests)),
                Err(error) => failures.push(format!("{root}: expected {expected:?}, got {error:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}

#[test]
fn list_reports_listing_deadline_when_unbounded() {
    fixture("pytest", &[], |ctx| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(360);
        let fake = Fake::new([cjin_tracer::Traced {
            code: None, over_limit: Some(deadline), seen: Some(deadline + std::time::Duration::from_secs(45)),
            why: "passed its deadline".into(), ..Default::default()
        }]);
        let config = &ctx.config.runners[0];
        let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(config, "sample").err().expect("listing should fail");
        let ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } = error else {
            panic!("{error:?}");
        };
        let [met]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(met.met, deadline);
        assert_eq!(message, met.cause);
        assert_eq!(met.fault.reason, "listing-timeout");
        assert_eq!(met.cause, "Listing sample was stopped at the 360 s deadline, with every process it started.");
    });
}

#[test]
fn list_keeps_good_tests_and_names_broken_files() {
    let files = ["sample/test_broken.py", "sample/test_ok.py"];
    fixture("pytest", &files, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join(files[0]), "import no_such_module_xyz\n").unwrap();
        std::fs::write(top.join(files[1]), "def test_ok(): pass\n").unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let runner = Pytest::new(ctx);
        let config = &ctx.config.runners[0];
        let rows: &[(&str, &[&str])] = &[
            ("sample", &["r:sample/test_ok.py::test_ok"]),
            ("sample/test_broken.py", &[]),
        ];
        for (root, expected) in rows {
            let discovery = runner.list(config, root).unwrap();
            assert_eq!(discovery.tests, *expected, "{root}");
            assert_eq!(discovery.uncollected.len(), 1, "{root}");
            assert_eq!(discovery.uncollected[0].path, "sample/test_broken.py", "{root}");
            assert!(discovery.uncollected[0].output.contains("no_such_module_xyz"), "{root}: {}", discovery.uncollected[0].output);
            assert!(!discovery.uncollected[0].unreadable, "{root}");
        }
        let case = TestCase::parse("r:sample/test_ok.py::test_ok", config).unwrap();
        let result = runner.run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}\n{}", result.why, result.output);
    });
}

#[cfg(unix)]
#[test]
fn list_carries_unreadable_files_and_keeps_good_tests() {
    use std::os::unix::fs::PermissionsExt;

    let files = ["sample/test_a.py", "sample/test_ok.py"];
    fixture("pytest", &files, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join(files[0]), "def test_a(): pass\n").unwrap();
        std::fs::write(top.join(files[1]), "def test_ok(): pass\n").unwrap();
        std::fs::set_permissions(top.join(files[0]), std::fs::Permissions::from_mode(0o000)).unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        if std::fs::read(top.join(files[0])).is_ok() {
            panic!("chmod 000 did not take: the runner is root");
        }
        let runner = Pytest::new(ctx);
        let config = &ctx.config.runners[0];
        let discovery = runner.list(config, "sample").unwrap();
        assert_eq!(discovery.tests, ["r:sample/test_ok.py::test_ok"]);
        assert_eq!(discovery.uncollected.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["sample/test_a.py"]);
        assert!(discovery.uncollected[0].unreadable);
    });
}

#[cfg(unix)]
#[test]
fn list_names_each_uncollected_file_with_its_mark() {
    use cjin_runner::Uncollected;
    use std::os::unix::fs::PermissionsExt;

    let files = ["sample/test_ok.py", "sample/test_broken.py", "sample/test_locked.py", "sample/test_fifo.py", "sample/test_dir.py", "sample/test_gone.py"];
    fixture("pytest", &files, |ctx| {
        let top = ctx.evaluator.top();
        for path in &files[..3] {
            std::fs::write(top.join(path), "def test_ok(): pass\n").unwrap();
        }
        std::fs::create_dir(top.join(files[4])).unwrap();
        std::fs::set_permissions(top.join(files[2]), std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read(top.join(files[2])).is_ok() {
            panic!("chmod 000 did not take: the runner is root");
        }
        tracer_fake::settle(top, Some(ctx.state));
        assert!(std::process::Command::new("mkfifo").arg(top.join(files[3])).status().unwrap().success());
        let tracer = Fake::new([cjin_tracer::Traced {
            code: Some(2),
            output: concat!(
                "CJIN_NODE sample/test_ok.py::test_ok\n",
                "CJIN_UNCOLLECTED {\"path\":\"sample/test_broken.py\",\"output\":\"E broken\"}\n",
                "CJIN_UNCOLLECTED {\"path\":\"sample/test_locked.py\",\"output\":\"E locked\"}\n",
                "CJIN_UNCOLLECTED {\"path\":\"sample/test_fifo.py\",\"output\":\"E fifo\"}\n",
                "CJIN_UNCOLLECTED {\"path\":\"sample/test_dir.py\",\"output\":\"E dir\"}\n",
                "CJIN_UNCOLLECTED {\"path\":\"sample/test_gone.py\",\"output\":\"E gone\"}\n",
                "CJIN_COUNT 1\n",
            ).into(),
            ..Default::default()
        }]);
        let result = Pytest::new(Execution { tracer: &tracer, ..ctx }).list(&ctx.config.runners[0], "sample");
        std::fs::set_permissions(top.join(files[2]), std::fs::Permissions::from_mode(0o600)).unwrap();
        let discovery = result.unwrap();
        assert_eq!(discovery.tests, ["r:sample/test_ok.py::test_ok"]);
        assert_eq!(discovery.uncollected, vec![
            Uncollected { path: "sample/test_broken.py".into(), output: "E broken".into(), unreadable: false },
            Uncollected { path: "sample/test_locked.py".into(), output: "E locked".into(), unreadable: true },
            Uncollected { path: "sample/test_fifo.py".into(), output: "E fifo".into(), unreadable: true },
            Uncollected { path: "sample/test_dir.py".into(), output: "E dir".into(), unreadable: false },
            Uncollected { path: "sample/test_gone.py".into(), output: "E gone".into(), unreadable: false },
        ]);
    });
}
