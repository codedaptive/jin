pub fn build_prefix(code: Option<i32>, signal: Option<i32>) -> &'static str {
    match (code, signal) {
        (Some(0), _) => "",
        (Some(_), _) | (None, Some(_)) => "1:",
        (None, None) => "4:",
    }
}
