use std::collections::BTreeSet;

pub(crate) fn untracked_line(source: &str, files: BTreeSet<&str>) -> String {
    format!(
        "{source}: its listing read {}, which git does not track; it is used for this call and not kept. Track it, or declare it as outside in jin.toml.",
        files.into_iter().collect::<Vec<_>>().join(", ")
    )
}
