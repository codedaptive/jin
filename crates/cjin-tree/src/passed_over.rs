pub fn passed_over(
    rel: &str,
    folder: bool,
    state: impl Fn(&str) -> bool,
    set_aside: impl Fn(&str) -> bool,
    holds_tracked: impl Fn(&str) -> bool,
) -> bool {
    let name = rel.rsplit_once('/').map_or(rel, |(_, name)| name);
    crate::python_cache(name) || state(rel) || set_aside(rel)
        || (folder && name.starts_with('.') && !holds_tracked(rel))
}

#[cfg(test)]
#[path = "passed_over_tests.rs"]
mod passed_over_tests;
