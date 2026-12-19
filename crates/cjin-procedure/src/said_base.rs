pub(crate) fn said_base(size: Option<String>, base: Option<&str>, plan: bool) -> Option<String> {
    let Some(line) = base else { return size };
    let size = size.unwrap_or_else(|| {
        let verb = if plan { "would run" } else { "runs" };
        format!("size: how many tests this proof {verb} is not yet known")
    });
    Some(format!("{}; {line}.", size.strip_suffix('.').unwrap_or(&size)))
}
