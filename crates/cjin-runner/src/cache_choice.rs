pub fn cache_choice(
    base: &str, cached: &[String], is_ancestor: &dyn Fn(&str, &str) -> Result<bool, String>,
) -> Result<Option<String>, String> {
    if cached.iter().any(|name| name == base) {
        return Ok(Some(base.to_owned()));
    }
    let mut eligible = Vec::new();
    for name in cached {
        if is_ancestor(name, base)? {
            eligible.push(name);
        }
    }
    'candidate: for &name in &eligible {
        for &other in &eligible {
            if name != other && is_ancestor(name, other)? {
                continue 'candidate;
            }
        }
        return Ok(Some(name.clone()));
    }
    Ok(None)
}

#[cfg(test)]
#[path = "cache_choice_tests.rs"]
mod tests;
