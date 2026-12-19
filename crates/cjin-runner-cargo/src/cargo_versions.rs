pub(super) fn cargo_versions(
    rustc_vv: Option<&str>,
    cargo_v: Option<&str>,
) -> Option<Vec<(String, String)>> {
    let version = |answer: &str, prefix: &str| {
        answer.lines().find_map(|line| line.strip_prefix(prefix))
            .map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
    };
    Some(vec![
        ("rustc".into(), version(rustc_vv?, "rustc ")?),
        ("cargo".into(), version(cargo_v?, "cargo ")?),
    ])
}
