pub(super) fn cargo_versions(rustc_vv: &str, cargo_v: &str) -> Option<Vec<(String, String)>> {
    let version = |answer: &str, prefix: &str| {
        answer.lines().find_map(|line| line.strip_prefix(prefix))
            .map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
    };
    Some(vec![
        ("rustc".into(), version(rustc_vv, "rustc ")?),
        ("cargo".into(), version(cargo_v, "cargo ")?),
    ])
}

#[cfg(test)]
#[path = "cargo_versions_tests.rs"]
mod tests;
