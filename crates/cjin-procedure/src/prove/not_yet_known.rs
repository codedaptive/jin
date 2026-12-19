pub(super) fn not_yet_known(id: &str, level: &str, files: &[&str]) -> String {
    let names: Vec<&str> = files.iter().take(3).copied().collect();
    let more = if files.len() > 3 { format!(" and {} more", files.len() - 3) } else { String::new() };
    format!(
        "{id} {level}: not yet known: the change reaches {}{more}, declaring no level; a proof lists {} first and \
         runs each one the runner lists tests in at every level its place allows, named with the line to add.",
        names.join(", "), if files.len() == 1 { "it" } else { "them" }
    )
}
