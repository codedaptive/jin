//! Dan uses the developer's installed Wuji, even under a scratch home.
use super::fixture::{registered, Fixture};
use std::path::Path;

#[test]
fn installed_ccwuji_version_records() {
    // The runner replaces HOME with a scratch folder at execution time.
    let program = Path::new(env!("HOME")).join(".local/bin/ccwuji");
    if !program.try_exists().unwrap() {
        return;
    }
    let fixture = Fixture::new();
    fixture.pytest(1, &format!("import subprocess; subprocess.run([{program:?}, '--version'], check=True)"));
    assert_eq!(fixture.run(&["prove", "--record"], 0)["ran"], 1);
    registered(&fixture, &program, 1);
}
