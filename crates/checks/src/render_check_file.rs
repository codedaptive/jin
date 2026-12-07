//! `render_check_file`: the text of a proposed `jin.toml`.

use std::collections::BTreeMap;

use crate::cargo_package::CargoPackage;
use crate::folder_file::folder_file;
use crate::is_cover_glob::is_cover_glob;
use crate::is_never_covered::is_never_covered;
use crate::manifest_file::MANIFEST_FILE;

const HEADER: &str = "\
# Checks proposed from this repository's shape. Edit them as the repository needs.
# Each cargo check selects its package by its manifest path: covers = \"package\" stands for that package, the
# packages it depends on by path, and the files at the top of the repository other than its .md files and its
# jin.toml.
# More in the \"Adopting ccjin\" section of ccjin's README.
";

const PYTEST_COMMENT: &str = "# pytest at the top of the repository, covering the whole repository.\n";

/// The whole `jin.toml` text: the header, then each package's checks in the order given, then the pytest check
/// when `pytest`. Ends with one newline.
///
/// A check whose id has an entry in `also` gets an `also` line as its table's last key, the paths in the order given,
/// each a TOML basic string with its `\`, `"` and control characters escaped (as every value is):
/// `also   = ["a", "b/"]`. A path `is_cover_glob` or `is_never_covered` names is left out, since `also` refuses
/// both; cli's init leaves both out first and names a glob-free folder in its note. A check with no entry, or none
/// left, gets no line, and an id in `also` that names no proposed check is ignored. Each table's `=` are aligned to
/// its longest key.
///
/// Each cargo check runs `cargo test --manifest-path <M>`, where `<M>` is the package's `Cargo.toml` relative to the
/// top, the proposed file's folder: `--manifest-path` rather than `-p <name>`, since `-p` is ambiguous when a
/// dependency shares the package's name. Its table names no `package`: the cover's package is read from that path.
/// A package gets a unit check running its library and binary tests when it has either target; a package with
/// neither gets none, since `--lib` would fail on it and it has nothing for a unit run. It gets an integration check
/// running only its `tests/` targets when it has one. The integration run quotes `'*'`: checks splits `run` with no
/// shell and refuses a bare `*` as needing one, so the quotes keep it literal and cargo matches its test targets
/// against the glob itself.
pub(crate) fn render_check_file(
    packages: &[CargoPackage],
    pytest: bool,
    also: &BTreeMap<String, Vec<String>>,
) -> String {
    let mut text = HEADER.to_owned();
    for package in packages {
        let name = &package.name;
        let manifest = command_word(&folder_file(&package.folder, MANIFEST_FILE));
        let cargo_test = format!("cargo test --manifest-path {manifest}");
        if package.lib || package.bins {
            let flags = [(package.lib, "--lib"), (package.bins, "--bins")];
            let targets: Vec<&str> = flags.into_iter().filter(|(on, _)| *on).map(|(_, flag)| flag).collect();
            text.push_str(&cargo_check(name, "unit", &format!("{cargo_test} {}", targets.join(" ")), also));
        }
        if package.integration {
            text.push_str(&cargo_check(name, "integration", &format!("{cargo_test} --test '*'"), also));
        }
    }
    if pytest {
        text.push('\n');
        text.push_str(PYTEST_COMMENT);
        text.push_str(&table(vec![("id", basic("pytest")), ("run", basic("pytest"))], "pytest", also));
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

/// One `[[check]]` table for package `name` at `level`, after a blank line.
fn cargo_check(name: &str, level: &str, run: &str, also: &BTreeMap<String, Vec<String>>) -> String {
    let id = format!("{name}-{level}");
    let keys = vec![("id", basic(&id)), ("run", basic(run)), ("covers", basic("package")), ("level", basic(level))];
    format!("\n{}", table(keys, &id, also))
}

/// A `[[check]]` table of `keys` (each value already TOML), then `id`'s `also` line when any of its paths is left
/// after those `also` refuses (a cover glob, a never-covered path) are taken out, every `=` aligned to the longest
/// key written.
fn table(mut keys: Vec<(&str, String)>, id: &str, also: &BTreeMap<String, Vec<String>>) -> String {
    let items: Vec<String> = also
        .get(id)
        .into_iter()
        .flatten()
        .filter(|path| !is_cover_glob(path) && !is_never_covered(path))
        .map(|path| basic(path))
        .collect();
    if !items.is_empty() {
        keys.push(("also", format!("[{}]", items.join(", "))));
    }
    let width = keys.iter().map(|(key, _)| key.len()).max().unwrap_or(0);
    let lines: String = keys.iter().map(|(key, value)| format!("{key:<width$} = {value}\n")).collect();
    format!("[[check]]\n{lines}")
}

/// `value` as a TOML basic string: `\` and `"` escaped, and every control character too, since TOML refuses them raw
/// in a basic string (tab aside, escaped all the same): backspace, tab, newline, form feed and carriage return as
/// `\b`, `\t`, `\n`, `\f` and `\r`, the others (U+0000 to U+001F, U+007F) as `\uXXXX`.
fn basic(value: &str) -> String {
    let mut text = String::from('"');
    for c in value.chars() {
        match c {
            '\\' => text.push_str("\\\\"),
            '"' => text.push_str("\\\""),
            '\u{8}' => text.push_str("\\b"),
            '\t' => text.push_str("\\t"),
            '\n' => text.push_str("\\n"),
            '\u{c}' => text.push_str("\\f"),
            '\r' => text.push_str("\\r"),
            c if c.is_ascii_control() => text.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => text.push(c),
        }
    }
    text.push('"');
    text
}

#[cfg(test)]
#[path = "render_check_file_tests.rs"]
mod render_check_file_tests;
