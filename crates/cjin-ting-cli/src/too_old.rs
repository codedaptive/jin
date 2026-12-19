pub(crate) fn too_old(version: &str) -> Option<bool> {
    let mut parts = version.split_whitespace().next()?.split('.').map(str::parse::<u32>);
    let number = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    parts.next().is_none().then_some(number < (1, 0, 1))
}
