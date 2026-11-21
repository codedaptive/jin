use std::collections::BTreeSet;

/// The text of a list file `tests-<hash>.txt`: the names sorted, each once, one to a line, each ending in `\n`.
pub fn test_list_text(names: &[String]) -> String {
    names.iter().collect::<BTreeSet<_>>().into_iter().map(|name| format!("{name}\n")).collect()
}
