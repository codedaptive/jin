/// The characters RE2 gives a meaning, each escaped with a backslash in a pattern.
const SPECIAL: &str = "\\.+*?()|[]{}^$";

/// A `go test -run` pattern that selects exactly the tests and subtests `names` names, or None when one pattern
/// cannot. go splits `-run` at each `/` into one pattern per level and matches each level of a test's name on its
/// own, with no tie between levels, so `^(A|B)$/^(x|y)$` runs every one of `A/x`, `A/y`, `B/x` and `B/y`. Each
/// name is split at `/` into levels; a name that is a prefix (by levels) of another named name is only its
/// container and is dropped. The remaining leaves must all have one depth and be every combination of their
/// distinct values at each level, else None: a mixed set would run tests not named, or miss some. The pattern is,
/// per level, `^(a|b|...)$` of the distinct values in first-seen order, each RE2-escaped, joined with `/`. None for
/// no names.
pub(crate) fn run_pattern(names: &[String]) -> Option<String> {
    let leaves = leaves(names);
    let depth = leaves.first()?.len();
    if leaves.iter().any(|leaf| leaf.len() != depth) {
        return None;
    }
    let levels: Vec<Vec<&str>> = (0..depth).map(|level| distinct(leaves.iter().map(|leaf| leaf[level]))).collect();
    if levels.iter().map(Vec::len).product::<usize>() != leaves.len() {
        return None;
    }
    let level_pattern = |values: &Vec<&str>| {
        let escaped: Vec<String> = values.iter().copied().map(escape).collect();
        format!("^({})$", escaped.join("|"))
    };
    Some(levels.iter().map(level_pattern).collect::<Vec<_>>().join("/"))
}

/// Each distinct name split into levels, leaving out a name that is a prefix by levels of another.
fn leaves(names: &[String]) -> Vec<Vec<&str>> {
    let split: Vec<Vec<&str>> = names.iter().map(|name| name.split('/').collect()).collect();
    let mut leaves: Vec<Vec<&str>> = Vec::new();
    for name in &split {
        let container = split.iter().any(|other| other.len() > name.len() && other.starts_with(name));
        if !container && !leaves.contains(name) {
            leaves.push(name.clone());
        }
    }
    leaves
}

/// The values in first-seen order, each once.
fn distinct<'a>(values: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut seen = Vec::new();
    for value in values {
        if !seen.contains(&value) {
            seen.push(value);
        }
    }
    seen
}

/// `value` with a backslash before each RE2 special character.
fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars() {
        if SPECIAL.contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
