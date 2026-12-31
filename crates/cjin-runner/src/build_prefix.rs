pub fn build_prefix(code: Option<i32>) -> &'static str {
    match code {
        Some(0) => "",
        Some(_) => "1:",
        None => "4:",
    }
}
