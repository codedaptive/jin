use crate::StepFault;

pub fn cache_choice(
    base: &str, cached: &[String],
    exists: &dyn Fn(&str) -> Result<bool, StepFault>,
    is_ancestor: &dyn Fn(&str, &str) -> Result<bool, StepFault>,
) -> Result<Option<String>, StepFault> {
    if cached.iter().any(|name| name == base) {
        return Ok(Some(base.to_owned()));
    }
    let mut eligible = Vec::new();
    for name in cached {
        if exists(name)? && is_ancestor(name, base)? {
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
