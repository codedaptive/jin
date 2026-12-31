pub fn old_name(name: &str) -> Option<(&str, u32, u128)> {
    let mut fields = name.strip_prefix(".old-")?.rsplitn(3, '-');
    let (nanos, pid, name) = (fields.next()?, fields.next()?, fields.next()?);
    if name.is_empty() || !pid.bytes().chain(nanos.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((name, pid.parse().ok()?, nanos.parse().ok()?))
}
