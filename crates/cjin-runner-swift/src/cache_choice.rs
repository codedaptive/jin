pub(crate) fn cache_choice(base: &str, cached: &[String], is_ancestor: &dyn Fn(&str, &str) -> bool) -> Option<String> {
    if cached.iter().any(|c| c == base) {
        return Some(base.into());
    }
    let eligible: Vec<_> = cached.iter().filter(|c| is_ancestor(c, base)).collect();
    eligible.iter().copied().find(|a| !eligible.iter().any(|b| a != b && is_ancestor(a, b))).cloned()
}

#[cfg(test)]
#[path = "cache_choice_tests.rs"]
mod tests;
