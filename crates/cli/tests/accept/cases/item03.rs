//! Item 3: a change to a covered file, to the check's entry, to its command or to a value in its env makes the check
//! run again; a change outside its cover does not, and neither does a new receipt under validation/tensile/.
use std::path::Path;

use crate::support::{cargo_runs, new_repo, receipt_files, run_case, tn, write_file, Checks, World};

/// A passing unit test and a passing doc test, so both `cargo test` and `cargo test --doc` prove something.
const LIB: &str = r#"/// ```
/// assert_eq!(demo::add(2, 2), 4);
/// ```
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[cfg(test)]
mod tests {
    #[test]
    fn t_pass() {
        assert_eq!(super::add(2, 2), 4);
    }
}
"#;

/// The check file: `demo` covers src/ and runs `run`, with `extra` lines added to its entry; `other` covers other/.
fn check_file(run: &str, extra: &str) -> String {
    format!(
        "[[check]]\nid = \"demo\"\nrun = \"{run}\"\ncovers = [\"src/\"]\n{extra}\n\
         [[check]]\nid = \"other\"\nrun = \"cargo test --doc\"\ncovers = [\"other/\"]\n"
    )
}

#[test]
#[ignore = "acceptance: make accept"]
fn item_03_what_makes_a_check_run_again() {
    run_case(3, |w, c| {
        let files = [
            ("tensile.toml", check_file("cargo test", "")),
            ("src/lib.rs", LIB.to_string()),
            ("README.md", "# demo\n".to_string()),
            ("other/a.txt", "a\n".to_string()),
        ];
        let files: Vec<(&str, &str)> = files.iter().map(|(rel, text)| (*rel, text.as_str())).collect();
        let repo = new_repo(w, "three", &files);
        run_demo(c, w, &repo, true, "the first run");

        write_file(&repo, "README.md", "# demo, edited\n");
        run_demo(c, w, &repo, false, "README.md edited (outside covers)");

        let other = tn(w, &repo, &["run", "other"]);
        let made = !receipt_files(&repo, "other").is_empty();
        c.check(made, &format!("tn run other leaves validation/tensile/other/<id>.json, saw {}", other.shown()));
        run_demo(c, w, &repo, false, "a new receipt under validation/tensile/other/");

        write_file(&repo, "src/lib.rs", &format!("{LIB}\npub fn edited() {{}}\n"));
        run_demo(c, w, &repo, true, "src/lib.rs edited (covered)");

        let level = "level = \"unit\"\n";
        write_file(&repo, "tensile.toml", &check_file("cargo test", level));
        run_demo(c, w, &repo, true, "the entry changed (level = \"unit\" added)");

        write_file(&repo, "tensile.toml", &check_file("cargo test --lib", level));
        run_demo(c, w, &repo, true, "the command changed to cargo test --lib");

        let env = |value: &str| format!("{level}env = {{ ACCEPT_X = \"{value}\" }}\n");
        write_file(&repo, "tensile.toml", &check_file("cargo test --lib", &env("1")));
        run_demo(c, w, &repo, true, "env ACCEPT_X = \"1\" added");

        write_file(&repo, "tensile.toml", &check_file("cargo test --lib", &env("2")));
        run_demo(c, w, &repo, true, "the env value changed to ACCEPT_X = \"2\"");
    });
}

/// `tn run demo` after `after`: it exits 0, and starts cargo test when `rerun`, nothing when not.
fn run_demo(c: &mut Checks, w: &World, repo: &Path, rerun: bool, after: &str) {
    let before = cargo_runs(w);
    let ran = tn(w, repo, &["run", "demo"]);
    let started = cargo_runs(w) - before;
    let (ok, want) = if rerun { (started >= 1, "runs again") } else { (started == 0, "starts nothing") };
    c.check(
        ok && ran.code == Some(0),
        &format!("after {after}, tn run demo {want} and exits 0, saw {started} cargo test calls, {}", ran.shown()),
    );
}
