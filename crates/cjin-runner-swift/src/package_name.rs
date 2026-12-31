pub(crate) fn package_name(root: &str) -> String {
    if root.is_empty() {
        return "+t".into();
    }
    let mut name = String::with_capacity(root.len());
    for ch in root.chars() {
        match ch {
            '+' => name.push_str("++"),
            '/' => name.push_str("+s"),
            '%' => name.push_str("+p"),
            _ => name.push(ch),
        }
    }
    name
}

#[cfg(test)]
#[path = "package_name_tests.rs"]
mod tests;
