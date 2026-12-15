//! Each case drives the installed command in its own disposable Git repository.

mod fixture;
mod project;
mod report;

use fixture::Repo;
use project::Language::{self, Python, Rust};

// Give each runner its own named test and deadline for the same contract.
macro_rules! both {
    ($name:ident, |$language:ident| $body:block) => {
        mod $name {
            use super::*;

            fn check($language: Language) $body

            #[test]
            fn rust() {
                check(Rust);
            }

            #[test]
            fn python() {
                check(Python);
            }
        }
    };
}

mod selection;
mod file_recording;

mod batches;
mod concurrency;
mod feedback;
mod graph;
mod identity;
mod runtime;
mod outputs;

/// Only sandbox-exec opens the profile. An invalid profile stops before applying a sandbox.
#[cfg(target_os = "macos")]
#[test]
fn protected_program_registers_its_own_read() {
    let repo = Python.repo();
    repo.write("profile.sb", "(invalid profile)");
    Python.add(&repo, "profile", "", r#"import subprocess
    result = subprocess.run(['/usr/bin/sandbox-exec', '-f', 'profile.sb', '/usr/bin/true'])
    assert result.returncode > 0"#);
    repo.record(1);
    repo.prove(1, &[]);
    repo.write("profile.sb", "(another invalid profile)");
    repo.prove(1, &[&Python.id("profile")]);
}

/// No diagnostic from the caller can turn a refused launch into proof.
#[cfg(target_os = "macos")]
#[test]
fn entitled_system_program_names_the_refusal() {
    let repo = Python.repo();
    Python.add(&repo, "entitled", "", r#"import subprocess
    try:
        subprocess.run(['/usr/bin/log', 'help'])
    except PermissionError:
        pass"#);
    repo.commit();
    let out = repo.json(&["prove", "--record"], 3);
    let reason = out["refusal"].as_str().unwrap();
    assert!(reason.contains("/usr/bin/log") && reason.contains("entitlements"), "{out}");
    assert_eq!(out["ran"], 0);
    assert_eq!(out["remaining"], 1);
}

/// A successful system utility reads through stdio, including on a second launch.
#[cfg(target_os = "macos")]
#[test]
fn protected_stdio_read_selects_only_its_reader() {
    let repo = Python.repo();
    repo.write("data.txt", "one\n");
    Python.add(&repo, "other", "", "pass");
    Python.add(&repo, "sed", "", r#"import subprocess
    for _ in range(2):
        assert subprocess.check_output(['/usr/bin/sed', '-n', '1p', 'data.txt']) in (b'one\n', b'two\n')"#);
    repo.record(2);
    repo.write("data.txt", "two\n");
    repo.prove(2, &[&Python.id("sed")]);
}
