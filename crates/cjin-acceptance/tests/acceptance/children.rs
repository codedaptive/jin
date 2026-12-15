// codechi:test rit
//! A traced pytest test can run another project or launch its own temporary programs.
use super::Python;

#[test]
fn nested_recording_keeps_each_projects_scans_private() {
    let repo = Python.repo();
    let binary = repo.cjin(&[]);
    repo.write("suite/test_nested.py", &format!(r#"import os, subprocess, sys

def test_nested(tmp_path):
    root = tmp_path / 'inner'
    root.mkdir()
    (root / 'jin.toml').write_text("[[runner]]\nname='inner'\nkind='pytest'\nroots=['tests']\n")
    (root / 'tests').mkdir()
    (root / 'tests/test_inner.py').write_text(
        "import os, sys\ndef test_inner():\n"
        "    assert sys.pycache_prefix != " + repr(sys.pycache_prefix) + "\n"
        "    assert " + repr(os.getenv('JIN_TOOLS')) + " not in os.environ['PATH'].split(os.pathsep)\n")
    def run(*args):
        subprocess.run(args, cwd=root, check=True,
                       env=dict(os.environ, CJIN_STATE_DIR=str(tmp_path / 'state')))
    run('git', 'init', '-q')
    run('git', 'add', '.')
    run('git', '-c', 'user.name=Fixture', '-c', 'user.email=test@example.invalid', 'commit', '-qm', 'inner')
    run({:?}, 'prove')
    run({:?}, 'prove')
"#, binary.get_program(), binary.get_program()));
    repo.record(1);
    repo.prove(1, &[]);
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
    repo.prove(1, &[]);
}

#[cfg(target_os = "macos")]
#[test]
fn temporary_copy_of_system_program_still_traces_its_inputs() {
    let repo = Python.repo();
    repo.write("input", "before");
    repo.write("suite/test_copy.py", r#"import shutil, subprocess

def test_copy(tmp_path):
    stub = tmp_path / 'claude'
    shutil.copyfile('/bin/cat', stub)
    stub.chmod(0o700)
    assert subprocess.check_output([stub, 'input']) in (b'before', b'after')
"#);
    repo.record(1);
    repo.prove(1, &[]);
    repo.write("input", "after");
    repo.prove(1, &[&Python.id("copy")]);
}
