const COPY_REASONS: [&str; 3] = [
    "the signed copy did not load the tracer",
    "the program changed during the run",
    "the installed program changed during the run",
];

pub fn protected_program(entry: &str) -> Option<&str> {
    if let Some(program) = entry.strip_suffix(" (TraceForbidden)") {
        return Some(program);
    }
    let program = entry.strip_suffix(" (Protected)")?;
    let failed = [" (cannot prepare traced copy: ", " (cannot start traced copy: "];
    if let Some((path, _)) = failed.iter().find_map(|prefix| program.split_once(prefix)) {
        return Some(path);
    }
    let copied = COPY_REASONS.iter().find_map(|reason| program.strip_suffix(')')?.strip_suffix(reason)?.strip_suffix(" ("));
    Some(copied.unwrap_or(program))
}
