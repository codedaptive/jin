pub(crate) fn moved_since_build(
    members: &mut [cjin_rows::Row],
    built: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    let moved = members.iter().find(|row| built.get(&row.name) != Some(&row.hash)).map(|row| row.name.clone());
    if moved.is_some() {
        for row in members {
            if let Some(hash) = built.get(&row.name) {
                row.hash = hash.clone();
            }
        }
    }
    moved
}
