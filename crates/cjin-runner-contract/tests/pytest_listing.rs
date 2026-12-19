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
fn list_returns_tests_and_untracked_import_row() {
    fixture("pytest", &["sample/test_ok.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_ok.py"), "import local_helper\ndef test_ok(): assert local_helper.X == 1\n").unwrap();
        std::fs::write(top.join("sample/local_helper.py"), "X = 1\n").unwrap();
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

#[cfg(unix)]
#[test]
fn list_reports_missing_tools() {
    use std::os::unix::fs::PermissionsExt;

    fixture("pytest", &[], |ctx| {
        let script = ctx.evaluator.top().join("python-output");
        let rows = [
            ("./cjin-missing-python3", None, Some("4:./cjin-missing-python3 is not installed\ntool fault: tool-missing; slower path: ./cjin-missing-python3 installed, then the same command")),
            ("./cjin-missing-custom", None, Some("4:./cjin-missing-custom is not installed\ntool fault: tool-missing; slower path: ./cjin-missing-custom installed, then the same command")),
            ("./python-output", Some("CJIN_TOOL_MISSING pytest"), Some("4:pytest is not installed\ntool fault: tool-missing; slower path: pytest installed, then the same command")),
            ("./python-output", Some("collection failed"), None),
            ("./python-output", Some("prefix CJIN_TOOL_MISSING pytest suffix"), None),
        ];
        let mut failures = Vec::new();
        for (program, output, expected) in rows {
            if let Some(output) = output {
                std::fs::write(&script, format!("#!/bin/sh\nprintf '%s\\n' '{output}'\nexit 1\n")).unwrap();
                std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            let mut config = ctx.config.runners[0].clone();
            config.program = Some(program.into());
            let result = Pytest::new(ctx).list(&config, "sample");
            let matched = match (&result, expected) {
                (Err(ListingError::Fatal(message)), Some(expected)) => message == expected,
                (Err(ListingError::Pending { .. }), None) => true,
                _ => false,
            };
            if !matched {
                failures.push(format!("{program} {output:?}: expected {expected:?}, got {:?}", result.err()));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}

#[test]
fn list_reports_listing_deadline_when_unbounded() {
    fixture("pytest", &[], |ctx| {
        let fake = Fake::new([cjin_tracer::Traced {
            code: None, over_limit: true, why: "passed its deadline".into(), ..Default::default()
        }]);
        let config = &ctx.config.runners[0];
        let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(config, "sample").err().expect("listing should fail");
        let message = match error {
            ListingError::Pending { message, .. } | ListingError::Fatal(message) => message,
        };
        assert!(message.contains("Listing sample failed (passed its deadline)"), "{message}");
    });
}

#[test]
fn list_collected_keeps_good_tests_and_reports_broken_files() {
    let files = ["sample/test_broken.py", "sample/test_ok.py"];
    fixture("pytest", &files, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join(files[0]), "import no_such_module_xyz\n").unwrap();
        std::fs::write(top.join(files[1]), "def test_ok(): pass\n").unwrap();
        let runner = Pytest::new(ctx);
        let config = &ctx.config.runners[0];
        let rows: &[(&str, &[&str])] = &[
            ("sample", &["r:sample/test_ok.py::test_ok"]),
            ("sample/test_broken.py", &[]),
        ];
        for (root, expected) in rows {
            let (discovery, uncollected) = runner.list_collected(config, root).unwrap();
            assert_eq!(discovery.tests, *expected, "{root}");
            assert_eq!(uncollected.len(), 1, "{root}");
            assert_eq!(uncollected[0].path, "sample/test_broken.py", "{root}");
            assert!(uncollected[0].output.contains("no_such_module_xyz"), "{root}: {}", uncollected[0].output);
        }
        let case = TestCase::parse("r:sample/test_ok.py::test_ok", config).unwrap();
        let result = runner.run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}\n{}", result.why, result.output);
        match runner.list(config, "sample") {
            Err(ListingError::Pending { message, .. }) => assert!(message.contains("sample/test_broken.py"), "{message}"),
            Err(error) => panic!("expected Pending, got {error:?}"),
            Ok(discovery) => panic!("expected Pending, got {:?}", discovery.tests),
        }
    });
}
