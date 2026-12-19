// codechi:test rit
//! Each trace owns its own scratch files. A refused test has no proof.
use super::*;
use std::fs;

#[test]
fn temporary_directory_at_module_import_is_not_an_input() {
    let repo = Python.repo();
    repo.write("suite/test_seed.py", r#"import tempfile
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
SEED = tempfile.TemporaryDirectory(prefix='land-v55-real-seed-', dir=ROOT)
def test_seed():
    path = Path(SEED.name) / 'data'
    path.write_text('seed')
    assert path.read_text() == 'seed'
"#);
    let report = repo.record(1);
    assert!(!report["findings"].to_string().contains("land-v55"), "{report}");
    assert!(!fs::read_dir(&repo.root).unwrap().flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("land-v55-real-seed-")));
    repo.prove(&[]);
}

both!(removed_outputs_do_not_invalidate_a_listing, |lang| {
    let repo = lang.repo();
    repo.write("data/input", "before");
    lang.add(&repo, "scratch", r#"
        let _ = std::fs::read_dir("../data").unwrap().count();
        std::fs::create_dir("../data/work").unwrap();
        std::fs::File::create_new("../data/work/temp").unwrap();
        std::fs::remove_dir_all("../data/work").unwrap();
    "#, r#"import os
    os.listdir('data')
    os.mkdir('data/work')
    open('data/work/temp', 'x').close()
    os.remove('data/work/temp')
    os.rmdir('data/work')"#);
    repo.record(1);
    repo.prove(&[]);
    repo.write("data/other", "after");
    repo.git(&["add", "data"]);
    repo.prove(&[&lang.id("scratch")]);
});

both!(leftover_names_its_owner_without_becoming_an_input, |lang| {
    let repo = lang.repo();
    lang.add(&repo, "owner", r#"
        std::fs::File::create_new("../kept").unwrap();
        assert!(std::fs::read("../kept").unwrap().is_empty());
        std::fs::create_dir("../scratch").unwrap();
    "#, "open('kept', 'x').close(); assert not open('kept').read(); import os; os.mkdir('scratch')");
    let result = repo.record(1);
    for text in [result["findings"].to_string(), repo.text(&["show"], 0)] {
        assert!(text.contains(&lang.id("owner")) && text.contains("kept") && text.contains("scratch"), "{text}");
    }
    repo.write("kept", "changed");
    repo.prove(&[]);
    assert_eq!(repo.json(&["tests-for", "kept"], 0)["tests"], serde_json::json!([]));
});

fn pending_message(report: &serde_json::Value, id: &str) -> String {
    assert!(report["refusal"].is_null(), "{report}");
    let why = &report::test(report, id)["why"];
    let Some([serde_json::Value::String(message)]) = why.as_array().map(Vec::as_slice) else {
        panic!("{report}");
    };
    let findings = report["findings"].as_array().unwrap_or_else(|| panic!("{report}"));
    assert_eq!(findings.iter().filter(|entry| entry.as_str() == Some(message.as_str())).count(), 1, "{report}");
    message.clone()
}

both!(next_recording_skips_the_editor_until_its_input_changes, |lang| {
    let repo = lang.repo();
    repo.write("data", "edit");
    lang.add(&repo, "a", r#"let path = "../data";
        let value = std::fs::read_to_string(path).unwrap();
        if value != "fixed" { std::fs::write(path, value + "!").unwrap(); }"#,
        "value = open('data').read()\n    if value != 'fixed': open('data', 'w').write(value + '!')");
    lang.add(&repo, "z", "", "pass");
    repo.commit();
    let first = repo.full(5);
    assert_eq!(first["ran"], 1, "{first}");
    assert_eq!(first["remaining"], 1);
    let peer = report::test(&first, &lang.id("z"));
    assert_eq!(peer["outcome"], "pass");
    let message = pending_message(&first, &lang.id("a"));
    assert!(message.contains("data changed while"), "{first}");
    let second = repo.full(5);
    assert_eq!(second["ran"], 0, "{second}");
    assert_eq!(second["answered"], 1);
    assert_eq!(report::test(&second, &lang.id("z"))["result_id"], peer["result_id"]);
    assert_eq!(second["remaining"], 1);
    assert_eq!(pending_message(&second, &lang.id("a")), message, "{second}");
    assert_eq!(fs::read_to_string(repo.root.join("data")).unwrap(), "edit!");
    repo.json(&["proven"], 1);
    repo.write("data", "fixed");
    let fixed = repo.full(0);
    report::counts(&fixed, 1);
    repo.prove(&[]);
});

both!(child_refusal_waits_for_changed_input, |lang| {
    let repo = lang.sample();
    repo.record(1);
    repo.write("switch", "on");
    lang.add(&repo, "child", r#"if std::fs::read_to_string("../switch").unwrap() == "on" {
        std::process::Command::new("sleep").arg("20").spawn().unwrap();
    }"#, "import subprocess\n    if open('switch').read() == 'on': subprocess.Popen(['sleep', '20'])");
    repo.git(&["add", "suite", "switch"]);
    let first = repo.json(&["prove"], 5);
    let why = pending_message(&first, &lang.id("child"));
    assert!(why.contains("left child"), "{first}");
    lang.add(&repo, "other", "", "pass");
    repo.git(&["add", "suite"]);
    let next = repo.json(&["prove"], 5);
    assert_eq!(pending_message(&next, &lang.id("child")), why, "{next}");
    assert_eq!(next["ran"], 1);
    repo.write("switch", "off");
    repo.prove(&[&lang.id("child")]);
});

#[test]
fn python_bytecode_creation_and_replacement_keep_the_package_proven() {
    let repo = Python.repo();
    repo.write("lib/dan/pool.py", "VALUE = 1");
    Python.add(&repo, "cache", "", r#"import os, sys, py_compile
    assert sys.pycache_prefix == os.environ['PYTHONPYCACHEPREFIX']
    assert sys.pycache_prefix.endswith('/state/' + os.path.basename(os.path.dirname(sys.pycache_prefix)) + '/pycache')
    assert 'pool.py' in os.listdir('lib/dan')
    py_compile.compile('lib/dan/pool.py', cfile='lib/dan/__pycache__/pool.pyc', doraise=True)"#);
    repo.record(1);
    let file = repo.root.join("lib/dan/__pycache__/pool.pyc");
    let before = fs::read(&file).unwrap();
    repo.write("lib/dan/pool.py", "VALUE = 200");
    repo.prove(&[&Python.id("cache")]);
    assert_ne!(fs::read(file).unwrap(), before);
    repo.prove(&[]);
}

#[test]
fn rewritten_tmp_path_script_and_its_peers_are_all_answered() {
    let repo = Python.repo();
    Python.add(&repo, "a", "", "pass");
    repo.write("suite/test_script.py", r#"import subprocess
def test_script(tmp_path):
    script = tmp_path / 'tools' / 'bash'
    script.parent.mkdir()
    script.write_text('#!/bin/sh\necho first\n')
    script.chmod(0o755)
    assert subprocess.check_output([script]) == b'first\n'
    script.write_text('#!/bin/sh\necho second\n')
    assert subprocess.check_output([script]) == b'second\n'
"#);
    Python.add(&repo, "z", "", "pass");
    repo.record(3);
    repo.prove(&[]);
}
