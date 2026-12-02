use crate::run::tool_at;

/// Programs that start the program a later word names, each read by `launched_at`: `xcrun swift test`,
/// `env X=1 swift test`.
const LAUNCHERS: &[&str] = &["env", "xcrun"];

/// The characters a `--filter` pattern, a regular expression, gives a meaning of their own.
const SPECIAL: &[char] = &['\\', '.', '+', '*', '?', '(', ')', '[', ']', '{', '}', '|', '^', '$'];

/// The check's `run` words narrowed to the named tests (spec s20 item 11, `--failed`), or None when no test is
/// named, the run does not start swift, or a name is a display name only (`"Adds wrongly"`, quotes kept); None runs
/// the check whole. `--filter` does not match display names, so that set cannot be narrowed. The run starts swift
/// when its program is swift by base name (a toolchain's `.../usr/bin/swift`) or the word one of `LAUNCHERS` starts
/// is swift (`tool_at`); under any other program (`make test`) `--filter` would be that program's argument. Each
/// distinct test, in the order first named, adds `--filter` and its name with the regular expression's special
/// characters escaped. An argument row `<fn> [<args>]` filters by `<fn>`, since `swift test` cannot pick one
/// argument, so it reruns the function's every row. The patterns are not anchored: Swift Testing's `--filter`
/// ignores `$` and `\b`, so a pattern also runs a test whose name contains it, which only widens the set. `run`'s
/// own words stay as they are.
pub fn filter_command(run: &[String], names: &[String]) -> Option<Vec<String>> {
    if names.is_empty() || names.iter().any(|name| name.starts_with('"')) {
        return None;
    }
    tool_at(run, "swift", |name| LAUNCHERS.contains(&name))?;
    let mut tests: Vec<&str> = Vec::new();
    for name in names {
        let test = name.split_once(" [").map_or(name.as_str(), |(function, _)| function);
        if !tests.contains(&test) {
            tests.push(test);
        }
    }
    let mut words = run.to_vec();
    for test in tests {
        words.push("--filter".to_string());
        words.push(test.chars().flat_map(escaped).collect());
    }
    Some(words)
}

/// `c`, after a backslash when it is special.
fn escaped(c: char) -> impl Iterator<Item = char> {
    SPECIAL.contains(&c).then_some('\\').into_iter().chain([c])
}
