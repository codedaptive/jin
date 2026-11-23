//! `render_check_file`: the text of a proposed `tensile.toml`.

use crate::cargo_package::CargoPackage;
use crate::folder_file::folder_file;

const HEADER: &str = "\
# Checks proposed from this repository's shape (SPEC-tensile-2026-11-20 s4). Edit them as the repository needs.
# Each cargo check selects its package by its manifest path: covers = \"package\" stands for that package, the
# packages it depends on by path, and the files at the top of the repository other than its .md files (s8).
";

const PYTEST: &str = "
# pytest at the top of the repository, covering the whole repository.
[[check]]
id  = \"pytest\"
run = \"pytest\"
";

/// The whole `tensile.toml` text: the header, then each package's checks in the order given, then the pytest check
/// when `pytest`. Ends with one newline.
///
/// Each cargo check runs `cargo test --manifest-path <M>`, where `<M>` is the package's `Cargo.toml` relative to the
/// top, the proposed file's folder: `--manifest-path` rather than `-p <name>`, since `-p` is ambiguous when a
/// dependency shares the package's name. Its table names no `package`: the cover's package is read from that path.
/// A package gets a unit check running its library and binary tests when it has either target; a package with
/// neither gets none, since `--lib` would fail on it and it has nothing for a unit run. It gets an integration check
/// running only its `tests/` targets when it has one. The integration run quotes `'*'`: checks splits `run` with no
/// shell and refuses a bare `*` as needing one, so the quotes keep it literal and cargo matches its test targets
/// against the glob itself.
pub(crate) fn render_check_file(packages: &[CargoPackage], pytest: bool) -> String {
    let mut text = HEADER.to_owned();
    for package in packages {
        let name = &package.name;
        let manifest = command_word(&folder_file(&package.folder, "Cargo.toml"));
        let cargo_test = format!("cargo test --manifest-path {manifest}");
        if package.lib || package.bins {
            let flags = [(package.lib, "--lib"), (package.bins, "--bins")];
            let targets: Vec<&str> = flags.into_iter().filter(|(on, _)| *on).map(|(_, flag)| flag).collect();
            text.push_str(&cargo_check(name, "unit", &format!("{cargo_test} {}", targets.join(" "))));
        }
        if package.integration {
            text.push_str(&cargo_check(name, "integration", &format!("{cargo_test} --test '*'")));
        }
    }
    if pytest {
        text.push_str(PYTEST);
    }
    text
}

/// `path` as one word of a `run` that checks' `split_command` gives back exactly: as it is when it holds only ASCII
/// letters, digits, `.`, `_`, `-` and `/`; otherwise double-quoted, with `\`, `"`, `$` and `` ` `` escaped, the
/// escapes `split_command` takes inside `"..."`.
fn command_word(path: &str) -> String {
    if path.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')) {
        return path.to_owned();
    }
    let mut word = String::from('"');
    for c in path.chars() {
        if matches!(c, '\\' | '"' | '$' | '`') {
            word.push('\\');
        }
        word.push(c);
    }
    word.push('"');
    word
}

/// One `[[check]]` table for package `name` at `level`, its `=` aligned, after a blank line. `run` goes into a TOML
/// basic string with its `\` and `"` escaped.
fn cargo_check(name: &str, level: &str, run: &str) -> String {
    let run = run.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\n[[check]]\nid     = \"{name}-{level}\"\nrun    = \"{run}\"\ncovers = \"package\"\nlevel  = \"{level}\"\n")
}
