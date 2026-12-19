pub fn held_open_line<'a>(programs: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut names: Vec<_> = programs.into_iter().collect();
    names.sort_unstable();
    names.dedup();
    let subject = match names.as_slice() {
        [] => return None,
        [name] => name.to_string(),
        _ => format!("{} each", names.join(", ")),
    };
    Some(format!("{subject} exited with its output held open by a process it left; what came later was not read"))
}
