use checks::Kind;

use super::probed_words::probed_words;
use super::test_check::check;

/// A check's kind, runner and run words, and the probed words expected for it.
type Row = (Kind, Option<&'static str>, &'static [&'static str], &'static [&'static str]);

#[test]
fn gives_the_words_the_version_probes_read() {
    let rows: [Row; 13] = [
        (Kind::Test, Some("pytest"), &["pytest", "-x", "t"], &["pytest"]),
        (Kind::Test, Some("pytest"), &["make", "pytest"], &["make"]),
        (Kind::Test, Some("pytest"), &["python3", "-m", "pytest", "a"], &["python3", "-m", "pytest"]),
        (Kind::Test, Some("pytest"), &["env", "CI=1", "pytest", "a"], &["env", "CI=1", "pytest"]),
        (Kind::Test, Some("pytest"), &["poetry", "run", "pytest", "-x"], &["poetry", "run", "pytest"]),
        (Kind::Test, Some("vitest"), &["node", "node_modules/.bin/vitest", "run"],
            &["node", "node_modules/.bin/vitest"]),
        (Kind::Test, Some("vitest"), &["node", "scripts/test.js", "run"],
            &["node", "scripts/test.js", "run"]),
        (Kind::Test, Some("vitest"), &["npx", "vitest", "run"], &["npx"]),
        (Kind::Test, Some("cargo"), &["cargo", "+nightly", "test"], &["cargo", "+nightly"]),
        (Kind::Test, Some("cargo"), &["cargo", "test", "+foo"], &["cargo"]),
        (Kind::Test, Some("cargo"), &["sh", "+nightly"], &["sh"]),
        (Kind::Command, None, &["go", "test"], &["go"]),
        (Kind::Test, Some("pytest"), &[], &[]),
    ];
    let mut failures = Vec::new();
    for (kind, runner, run, expected) in rows {
        let words = probed_words(&check(kind, runner, run));
        if words != expected {
            failures.push(format!("{run:?}: {words:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
