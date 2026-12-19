pub fn cache_choice(
    base: &str, cached: &[String],
    exists: &dyn Fn(&str) -> Result<bool, String>,
    is_ancestor: &dyn Fn(&str, &str) -> Result<bool, String>,
) -> Result<(Option<String>, Vec<String>), String> {
    if cached.iter().any(|name| name == base) {
        return Ok((Some(base.to_owned()), vec![]));
    }
    let mut gone = Vec::new();
    let mut eligible = Vec::new();
    for name in cached {
        if !exists(name)? {
            gone.push(name.clone());
            continue;
        }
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
        return Ok((Some(name.clone()), gone));
    }
    Ok((None, gone))
}

#[cfg(test)]
#[path = "cache_choice_tests.rs"]
mod tests;
