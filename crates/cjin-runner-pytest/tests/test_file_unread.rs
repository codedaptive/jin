// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::WT;
use cjin_runner::Runner;
use cjin_runner_pytest::Pytest;
use cjin_tracer::{Process, Traced, Tracer};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

struct ScansTracer(tracer_fake::Fake);

impl Tracer for ScansTracer {
    fn trace(
        &self, program: &str, args: &[String], cwd: &Path, keep: &[String],
        env: &[(String, String)], limit: Duration,
    ) -> Traced {
        std::fs::write(
            &args[2],
            b"P{\"sample/test_a.py::test_one\":[\"pass\",\"\",1,[]]}\0done\0",
        ).unwrap();
        self.0.trace(program, args, cwd, keep, env, limit)
    }
}

#[test]
fn a_traced_run_whose_reads_miss_its_test_file_covers_every_tracked_file_and_names_the_fault_once() {
    const PYTHON: &str = "/usr/local/bin/python3";
    const APP: &str = "/opt/py/Python.app/Contents/MacOS/Python";
    for (label, program, image, read_test_file, lost, root) in [
        ("test file unread", "python3", PYTHON, false, None, false),
        ("test file read", "python3", PYTHON, true, None, false),
        ("root ReadLost by the launcher's name", "python3", APP, false, Some(PYTHON), true),
        ("root ReadLost by its image", "python3", "/usr/bin/python3.12", false, Some("/usr/bin/python3.12"), true),
        ("root ReadLost by the configured launcher path", "/opt/py/bin/python3", APP, false, Some("/opt/py/bin/python3"), true),
        ("another program ReadLost", "python3", PYTHON, false, Some("/usr/local/bin/node"), false),
        ("another python3 ReadLost under a configured launcher", "/opt/py/bin/python3", APP, false, Some(PYTHON), false),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let top = temp.path().canonicalize().unwrap();
        std::fs::create_dir(top.join("sample")).unwrap();
        std::fs::write(top.join("sample/test_a.py"), "def test_one():\n    pass\n").unwrap();
        std::fs::write(top.join("sample/data.txt"), "data").unwrap();
        std::fs::write(top.join("sample/other.txt"), "other").unwrap();
        let held = tempfile::tempdir().unwrap();
        let state = held.path().join("state");
        let evaluator = Evaluator::new(&top);
        let config = JinConfig {
            runners: vec![RunnerConfig {
                name: "r".into(), kind: "pytest".into(), roots: vec!["sample".into()],
                program: Some(program.into()),
            }],
            ..Default::default()
        };
        let tracked: BTreeSet<String> = ["sample/test_a.py", "sample/data.txt", "sample/other.txt"]
            .into_iter().map(str::to_owned).collect();
        let case = TestCase::parse("r:sample/test_a.py::test_one", &config.runners[0]).unwrap();
        let mut reads = BTreeSet::from([top.join("sample/data.txt")]);
        if read_test_file {
            reads.insert(top.join("sample/test_a.py"));
        }
        let kinds = reads.iter().cloned().map(|path| (path, WT)).collect();
        let unseen: Vec<String> = lost.iter().map(|path| format!("{path} (ReadLost)")).collect();
        let tracer = ScansTracer(tracer_fake::Fake::new([Traced {
            code: Some(0),
            output: "1 passed in 0.01s\n".into(),
            processes: [(4242, Process {
                parent: std::process::id(), image: image.into(), ..Default::default()
            })].into(),
            reads, kinds, unseen, ..Default::default()
        }]));
        let runner = Pytest::new(Execution {
            config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, events: None,
        });
        let result = runner.run(&case).unwrap_or_else(|error| panic!("{label}: {error:?}"));
        let notes = runner.notes();
        let members = result.group.as_ref().map(|(_, _, members)| members.as_slice()).unwrap_or_default();
        assert_eq!(result.outcome, "pass", "{label}: notes={notes:?}, rows={:?}, group={members:?}", result.rows);
        let own = format!(
            "r:sample/test_a.py::test_one: the tracer recorded no read of its test file {}/sample/test_a.py, a tracer fault (inputs not known): results cover every tracked file",
            top.display()
        );
        let mut expected: Vec<String> = lost.iter()
            .map(|path| format!("r:sample/test_a.py::test_one: the tracer could not see {path} (ReadLost). Its reads are unknown."))
            .collect();
        if !read_test_file && !root {
            expected.push(own);
        }
        expected.sort();
        assert_eq!(notes, expected, "{label}: rows={:?}, group={members:?}", result.rows);
        let other = result.rows.iter().chain(members).any(|row| row.kind == WT && row.name == "sample/other.txt");
        if read_test_file {
            assert!(!other, "{label}: notes={notes:?}, rows={:?}, group={members:?}", result.rows);
        } else {
            for file in &tracked {
                assert!(members.iter().any(|row| row.kind == WT && row.name == *file),
                    "{label}: missing {file}; notes={notes:?}, rows={:?}, group={members:?}", result.rows);
            }
        }
    }
}
