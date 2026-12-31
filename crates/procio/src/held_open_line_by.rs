use crate::Holder;

pub fn held_open_line_by<'a>(programs: impl IntoIterator<Item = &'a str>, holders: &[Holder]) -> Option<String> {
    let mut names: Vec<_> = programs.into_iter().collect();
    names.sort_unstable();
    names.dedup();
    let subject = match names.as_slice() {
        [] => return None,
        [name] => name.to_string(),
        _ => format!("{} each", names.join(", ")),
    };
    let mut unique: Vec<_> = holders.iter().collect();
    unique.sort_by_key(|h| h.pid);
    unique.dedup_by_key(|h| h.pid);
    let who = if unique.len() > 1 { "processes" } else { "a process" };
    let details = if unique.is_empty() {
        String::new()
    } else {
        let entries: Vec<_> = unique.iter().map(|h| format!("{}, pid {}", h.program, h.pid)).collect();
        format!(" ({})", entries.join("; "))
    };
    Some(format!("{subject} exited with its output held open by {who} it left{details}; what came later was not read"))
}
