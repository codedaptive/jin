pub(crate) fn code_zones(id: &str, shared: &[String]) -> Vec<String> {
    let mut zones = vec![id.to_owned()];
    zones.extend(shared.iter().filter(|other| *other != id).cloned());
    zones
}
