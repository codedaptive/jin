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
fn list_keeps_reads_only_for_complete_traces() {
    let uncollected = "CJIN_UNCOLLECTED {\"path\":\"sample/test_broken.py\",\"output\":\"import failed\"}\n";
    let finished = format!("{uncollected}CJIN_COUNT 0\nCJIN_ENV []\n");
    let missing_pytest = "Traceback (most recent call last):\n  ...\nModuleNotFoundError: No module named 'pytest'\n";
    let rows: &[(&str, Option<i32>, &str, &[&str], bool)] = &[
        ("no exit code", None, uncollected, &[], false),
        ("protected program", Some(2), &finished, &["/usr/bin/other (TraceForbidden)"], false),
        ("unseen program", Some(2), &finished, &["/tmp/other (tracer lost reads)"], false),
        ("pytest missing", Some(1), missing_pytest, &[], false),
        ("complete trace", Some(2), &finished, &[], true),
    ];
    fixture("pytest", &[], |ctx| {
        let mut failures = Vec::new();
        for (name, code, output, unseen, expected_reads) in rows {
            let fake = Fake::new([cjin_tracer::Traced {
                code: *code, output: (*output).into(), unseen: unseen.iter().map(|entry| (*entry).into()).collect(),
                ..Default::default()
            }]);
            match Pytest::new(Execution { tracer: &fake, ..ctx }).list(&ctx.config.runners[0], "sample") {
                Err(ListingError::Pending { reads, .. }) if reads.is_some() == *expected_reads => eprintln!("{name}: passed"),
                Err(ListingError::Pending { reads, .. }) => failures.push(format!(
                    "{name}: expected reads {}, got {}", if *expected_reads { "Some" } else { "None" },
                    if reads.is_some() { "Some" } else { "None" }
                )),
                Err(error) => failures.push(format!("{name}: expected Pending, got {error:?}")),
                Ok(discovery) => failures.push(format!("{name}: expected Pending, got {:?}", discovery.tests)),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}

#[test]
fn list_collected_keeps_good_tests_and_reports_broken_files() {
    let files = [
        ("sample/test_broken.py", "import no_such_module_xyz\n"),
        ("sample/test_ok.py", "def test_ok(): pass\n"),
        ("sample/test_letters.py", "from labx.letters import letters\ndef test_letters(): assert letters() == 1\n"),
        ("sample/test_letters_untracked.py", "from laby.letters import letters\ndef test_letters(): assert letters() == 1\n"),
        ("labx/__init__.py", ""),
        ("labx/codes.py", "BASES = 1\n"),
        ("labx/letters.py", "from .codes import BASES, FINDER_PREFIX\ndef letters(): return BASES\n"),
    ];
    fixture("pytest", &files.map(|(path, _)| path), |ctx| {
        let top = ctx.evaluator.top();
        std::fs::create_dir(top.join("labx")).unwrap();
        std::fs::create_dir(top.join("laby")).unwrap();
        for (path, text) in files {
            std::fs::write(top.join(path), text).unwrap();
        }
        for (path, text) in [
            ("laby/__init__.py", ""),
            ("laby/codes.py", "BASES = 1\n"),
            ("laby/letters.py", "from .codes import BASES, FINDER_PREFIX\ndef letters(): return BASES\n"),
        ] {
            std::fs::write(top.join(path), text).unwrap();
        }
        let runner = Pytest::new(ctx);
        let config = &ctx.config.runners[0];
        let rows: &[(&str, &[&str], usize)] = &[
            ("sample", &["r:sample/test_ok.py::test_ok"], 3),
            ("sample/test_broken.py", &[], 1),
        ];
        for (root, expected, count) in rows {
            let (discovery, uncollected) = runner.list_collected(config, root).unwrap();
            assert_eq!(discovery.tests, *expected, "{root}");
            assert_eq!(uncollected.len(), *count, "{root}");
            let broken = uncollected.iter().find(|file| file.path == "sample/test_broken.py").unwrap();
            assert!(broken.output.contains("no_such_module_xyz"), "{root}: {}", broken.output);
        }
        let case = TestCase::parse("r:sample/test_ok.py::test_ok", config).unwrap();
        let result = runner.run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}\n{}", result.why, result.output);
        let rows = [
            ("sample", Some("sample/test_broken.py"), false),
            ("sample/test_letters.py", None, true),
            ("sample/test_letters_untracked.py", None, false),
        ];
        let mut failures = Vec::new();
        for (root, named, keep_reads) in rows {
            let problem = match runner.list(config, root) {
                Err(ListingError::Pending { message, reads, .. }) => {
                    if named.is_some_and(|path| !message.contains(path)) {
                        Some(format!("{root}: Pending message did not name {}", named.unwrap()))
                    } else {
                        match (keep_reads, reads) {
                            (false, None) => None,
                            (true, Some(rows)) if ["labx/letters.py", "labx/codes.py"].iter().all(|path|
                                rows.iter().any(|row| row.kind == cjin_rows::WT && row.name == *path))
                                && rows.iter().any(|row| row.kind == cjin_rows::DECL && row.name == "platform") => None,
                            _ => Some(format!("{root}: Pending reads did not match the contract")),
                        }
                    }
                }
                Err(error) => Some(format!("{root}: expected Pending, got {error:?}")),
                Ok(discovery) => Some(format!("{root}: expected Pending, got {:?}", discovery.tests)),
            };
            match problem {
                Some(problem) => failures.push(problem),
                None => eprintln!("{root}: passed"),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}
