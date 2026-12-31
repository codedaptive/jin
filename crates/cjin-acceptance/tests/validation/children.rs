// codechi:test validation
//! A traced pytest test can run another project or launch its own temporary programs.
#[cfg(unix)]
use super::Python;

#[cfg(unix)]
#[test]
fn nested_recording_keeps_each_projects_scans_private() {
    let repo = Python.repo();
    let binary = repo.cjin(&[]);
    repo.write("suite/test_nested.py", &format!(r##"import os, subprocess, sys

def test_nested(tmp_path):
    root = tmp_path / 'inner'
    root.mkdir()
    (root / 'jin.toml').write_text("levels=['zut']\n[[runner]]\nname='inner'\nkind='pytest'\nroots=['tests']\n")
    (root / 'tests').mkdir()
    (root / 'tests/test_inner.py').write_text(
        "# codechi:test zut\nimport os, sys\ndef test_inner():\n"
        "    assert sys.pycache_prefix != " + repr(sys.pycache_prefix) + "\n"
        "    assert " + repr(os.getenv('JIN_TOOLS')) + " not in os.environ['PATH'].split(os.pathsep)\n")
    ting = tmp_path / 'ccting'
    ting.write_text("#!/bin/sh\n"
        "case \"$1\" in\n"
        "--version) echo '1.0.1 (stand-in)' ;;\n"
        "status) echo '{{\"initialized\":true,\"projectPath\":\"'\"$3\"'\",\"version\":\"1.1.2\",\"pendingChanges\":{{\"added\":0,\"modified\":0,\"removed\":0}},\"rebuildInProgress\":false,\"index\":{{\"state\":\"complete\",\"reindexRecommended\":false,\"filesNeedingReindex\":0}}}}' ;;\n"
        "tests) echo '{{\"tests\":[{{\"path\":\"tests/test_inner.py\",\"level\":\"zut\"}}]}}' ;;\n"
        "*) cat >/dev/null; echo '{{\"affectedTests\":[],\"completeness\":{{\"complete\":true,\"reasons\":[]}}}}' ;;\n"
        "esac\n")
    ting.chmod(0o755)
    def run(*args):
        subprocess.run(args, cwd=root, check=True,
                       env=dict(os.environ, CJIN_STATE_DIR=str(tmp_path / 'state'), CJIN_CCTING=str(ting)))
    run('git', 'init', '-q')
    (root / '.git/info/exclude').write_text('.ccting/\n')
    run('git', 'add', '.')
    run('git', '-c', 'user.name=Fixture', '-c', 'user.email=test@example.invalid', 'commit', '-qm', 'inner')
    run({cjin:?}, 'prove', '--level', 'zut', '--full', '--because', 'the inner project asks')
    run({cjin:?}, 'prove', '--level', 'zut')
"##, cjin = binary.get_program()));
    repo.record(1);
    repo.prove(&[]);
}

#[cfg(target_os = "macos")]
#[test]
fn login_shell_and_temporary_script_record_and_prove() {
    let repo = Python.repo();
    repo.write("suite/test_login.py", r#"import subprocess

def test_login(tmp_path):
    subprocess.run(['zsh', '-lc', 'true'], check=True)
    stub = tmp_path / 'stub'
    stub.write_text('#!/bin/sh\necho ok\n')
    stub.chmod(0o700)
    assert subprocess.check_output([stub]) == b'ok\n'
"#);
    repo.record(1);
    repo.prove(&[]);
}

#[cfg(target_os = "macos")]
#[test]
fn system_program_a_test_starts_runs_untraced_and_is_named_once() {
    let repo = Python.repo();
    repo.write("input", "before");
    repo.write("suite/test_cat.py", r#"import subprocess

def test_cat():
    assert subprocess.check_output(['/bin/cat', 'input']) == b'before'
"#);
    let out = repo.record(1);
    assert!(out["refusal"].is_null(), "{out}");
    let line = out["findings"].as_array().unwrap().iter()
        .filter_map(|f| f.as_str())
        .find(|f| f.contains("not observed"))
        .unwrap_or_else(|| panic!("no not-observed line: {out}"));
    assert_eq!(line.matches("/bin/cat").count(), 1, "{out}");
    repo.prove(&[]);
}
