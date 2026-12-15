// codechi:test rit
//! The registration, the saved finding and the next selection must agree.
use super::*;

both!(the_file_union_reopens_both_cases_once_and_a_new_isolation_reruns_nothing, |lang| {
    let repo = lang.repo();
    let (file, first, second) = match lang {
        Python => {
            let file = "suite/test_pair.py";
            repo.write(file, r#"def test_a(): assert open('a').read()
def test_b(): assert open('b').read()
"#);
            (file, "py:suite/test_pair.py::test_a", "py:suite/test_pair.py::test_b")
        }
        Rust => {
            let file = "suite/tests/pair.rs";
            repo.write(file, r#"#[test] fn a() { std::fs::read("../a").unwrap(); }
#[test] fn b() { std::fs::read("../b").unwrap(); }
"#);
            (file, "rs:suite/test/pair::a", "rs:suite/test/pair::b")
        }
    };
    repo.write("a", "1");
    repo.write("b", "1");
    repo.record(2);
    let shown = repo.text(&["show", "--findings"], 0);
    assert!(shown.contains(&format!("{file} is a per-case candidate")), "{shown}");
    repo.write("a", "2");
    repo.prove(2, &[first, second]);
    repo.write("a", "changed again");
    repo.prove(2, &[first]);
    let mut config = std::fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    if !config.contains("[feedback]") { config.push_str("\n[feedback]\n"); }
    repo.write("jin.toml", &format!("{config}\nper_case = [{file:?}]\n"));
    repo.prove(2, &[]);
    repo.write("a", "3");
    repo.prove(2, &[first]);
});

#[test]
fn a_crashed_pytest_process_cannot_answer_for_its_peer() {
    let repo = Python.repo();
    repo.write("suite/test_pair.py", r#"import os, sys
def test_a():
    if len([n for n in sys.argv if '::test_' in n]) > 1: os._exit(3)
def test_b(): pass
"#);
    repo.record(2);
    repo.prove(2, &[]);
}

#[test]
fn a_file_can_share_its_own_temporary_outputs_between_cases() {
    let repo = Python.repo();
    repo.write("suite/test_pair.py", r#"from pathlib import Path
from tempfile import TemporaryDirectory

scratch = TemporaryDirectory(dir=Path.cwd())
output = Path(scratch.name) / 'result'

def test_create():
    output.write_text('created')

def test_read():
    assert output.read_text() == 'created'
"#);
    repo.record(2);
    repo.prove(2, &[]);
}

/// Changing the login must leave the untouched file answered, including a bulk environment copy.
#[test]
fn a_different_ssh_socket_reopens_only_the_named_reader() {
    let repo = Python.repo();
    let config = std::fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    repo.write("jin.toml", &format!("caller_env=['SSH_AUTH_SOCK','TERM_SESSION_ID','TMPDIR']\n{config}"));
    Python.add(&repo, "ordinary", "", "import os\n    assert 'SSH_AUTH_SOCK' not in dict(os.environ)");
    Python.add(&repo, "reader", "", "import os\n    assert os.environ.get('SSH_AUTH_SOCK') in ('one', 'two')");
    repo.commit();
    let prove = |args: &[&str], socket: &str, terminal: &str| {
        repo.json_with_env(args, 0, &[("SSH_AUTH_SOCK", socket), ("TERM_SESSION_ID", terminal)])
    };
    report::counts(&prove(&["prove"], "one", "a"), 2, 2);
    let changed = prove(&["prove"], "two", "b");
    report::counts(&changed, 2, 1);
    assert_eq!(report::test(&changed, &Python.id("reader"))["why"], serde_json::json!(["SSH_AUTH_SOCK"]));
    report::counts(&prove(&["prove"], "two", "c"), 2, 0);
}
