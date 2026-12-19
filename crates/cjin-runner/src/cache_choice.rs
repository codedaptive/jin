pub fn cache_choice(base: &str, cached: &[String], is_ancestor: &dyn Fn(&str, &str) -> bool) -> Option<String> {
    if cached.iter().any(|name| name == base) {
        return Some(base.to_owned());
    }
    let eligible: Vec<_> = cached.iter().filter(|name| is_ancestor(name, base)).collect();
    eligible.iter().copied().find(|name| {
        !eligible.iter().any(|other| name != other && is_ancestor(name, other))
    }).cloned()
}

#[cfg(test)]
#[path = "cache_choice_tests.rs"]
mod tests;
