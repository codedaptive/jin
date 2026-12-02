use super::is_js_launcher::is_js_launcher;
use crate::run::tool_at;

/// vitest's options that set the test name pattern; it takes one, so a run that sets it cannot be narrowed safely.
const PATTERN_FLAGS: &[&str] = &["-t", "--testNamePattern"];
/// The characters a JavaScript regular expression gives a meaning, escaped in a name.
const REGEX_SPECIAL: &[char] = &['\\', '^', '$', '.', '*', '+', '?', '(', ')', '[', ']', '{', '}', '|'];

/// The check's `run` words narrowed to the named tests (spec s20 item 11, `--failed`), or None when they cannot be, and
/// None runs the check whole: no name is given, no name is a vitest name `<file> > ... > <test>`, the run does not
/// start vitest, or `run` already sets a pattern (`-t`, `--testNamePattern`, either with `=`). The run starts vitest
/// when its program is vitest or the word a JavaScript launcher (`is_js_launcher`) starts is vitest (`tool_at`). Under
/// any other program (`make test`, `make vitest`) or through a package script (`npm test`) the added words would not
/// reach vitest: make reads `-t` as touch, exits 0 and runs no test. Each named file, in first-seen order, is added as
/// a positional filter, then `-t` and one pattern matching any of the names: `(?:^| )(?:<a>|<b>)$`, each alternative
/// the name after its file with its parts regular-expression-escaped and each ` > ` between them turned into
/// `(?: | > )`. vitest 5.1.1 matches `-t` against a test's `fullTestName`, its suite and test names joined by " > ";
/// vitest 4.1.12 matches them joined by spaces (`getTaskFullName`, @vitest/runner), so each alternative accepts
/// either separator.
/// The pattern also matches a longer name that ends the same way after a space, so the run may hold a little more
/// than named, never less.
pub fn failed_command(run: &[String], names: &[String]) -> Option<Vec<String>> {
    let sets_pattern = |word: &String| {
        PATTERN_FLAGS.iter().any(|flag| word == flag || word.strip_prefix(flag).is_some_and(|rest| rest.starts_with('=')))
    };
    if tool_at(run, "vitest", is_js_launcher).is_none() || run.iter().any(sets_pattern) {
        return None;
    }
    let mut files: Vec<&str> = Vec::new();
    let mut alternatives: Vec<String> = Vec::new();
    for (file, rest) in names.iter().filter_map(|name| name.split_once(" > ")) {
        if !files.contains(&file) {
            files.push(file);
        }
        alternatives.push(rest.split(" > ").map(escape).collect::<Vec<_>>().join("(?: | > )"));
    }
    if alternatives.is_empty() {
        return None;
    }
    let mut words = run.to_vec();
    words.extend(files.into_iter().map(str::to_string));
    words.push("-t".to_string());
    words.push(format!("(?:^| )(?:{})$", alternatives.join("|")));
    Some(words)
}

/// `text` with each regular expression special character preceded by a backslash.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if REGEX_SPECIAL.contains(&c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
