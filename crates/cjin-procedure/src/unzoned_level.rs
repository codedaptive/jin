pub(crate) fn unzoned_level(file: &str, level: &str, above: Option<&str>) -> String {
    let above = above.unwrap_or("<the level above the zones>");
    format!("{file} declares level {level}, a zone level, but lies in no zone, so it runs as a test above the zones. \
        Fix one of two ways: add its path to the zone whose code it tests (paths = [..., {file:?}] in that [[zone]] of jin.toml), \
        or declare a level above the zones (codechi:test {above}).")
}
