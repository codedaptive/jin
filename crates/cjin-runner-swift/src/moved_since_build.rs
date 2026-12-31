pub(crate) fn moved_since_build(
    members: &mut [cjin_rows::Row],
    built: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    let moved = members.iter()
        .find(|row| cjin_rows::never_equal(&row.hash) || built.get(&row.name).is_none_or(|h| cjin_rows::never_equal(h) || h != &row.hash))
        .map(|row| row.name.clone());
    if moved.is_some() {
        for row in members {
            if let Some(hash) = built.get(&row.name) {
                row.hash = hash.clone();
            }
        }
    }
    moved
}

#[cfg(test)]
#[path = "moved_since_build_tests.rs"]
mod tests;
