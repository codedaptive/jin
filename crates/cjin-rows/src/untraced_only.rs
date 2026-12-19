pub fn untraced_only(message: &str) -> bool {
    let Some((id, rest)) = message.split_once(": the tracer could not see ") else { return false };
    let Some((programs, tail)) = rest.split_once(". Its reads are unknown.") else { return false };
    if id.is_empty() || id.contains(". ") || !programs.split(", ").all(unseen_entry) {
        return false;
    }
    let tail = tail.strip_prefix(" A child did not announce its start. It may have been killed before the tracer loaded.").unwrap_or(tail);
    let tail = tail.strip_suffix(" Repeat the same command. If it recurs, report this tracer fault to Jin's creator.").unwrap_or(tail);
    if tail.is_empty() {
        return true;
    }
    let Some(tail) = tail.strip_prefix(" Use a traceable copy of the program.") else { return false };
    tail.is_empty() || tail.strip_prefix(" Homebrew provides traceable copies through ")
        .and_then(|names| names.strip_suffix('.'))
        .is_some_and(|names| names.split(", ").all(|name| {
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }))
}

fn unseen_entry(entry: &str) -> bool {
    let Some((program, reason)) = entry.strip_suffix(')').and_then(|s| s.rsplit_once(" (")) else { return false };
    !program.is_empty() && !reason.is_empty() && !entry.contains(". ") && !entry.contains(": the tracer could not see ")
}
