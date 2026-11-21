//! select_checks: the checks a call names, by id or by folder, and by level.
use checks::Check;

/// The checks `selectors` and `level` name, in the given order. No selectors names every check; a selector names
/// the check of that id and every check whose check file is in that folder or below it. A level, when given, keeps
/// only the checks of that level.
pub fn select_checks<'a>(checks: &'a [Check], selectors: &[String], level: Option<&str>) -> Vec<&'a Check> {
    checks
        .iter()
        .filter(|check| selectors.is_empty() || selectors.iter().any(|selector| names(selector, check)))
        .filter(|check| level.is_none() || check.level.as_deref() == level)
        .collect()
}

fn names(selector: &str, check: &Check) -> bool {
    let folder = check.file.rsplit_once('/').map_or("", |(folder, _)| folder);
    let selector = selector.trim_end_matches('/');
    selector == check.id
        || selector.is_empty()
        || selector == "."
        || folder.strip_prefix(selector).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
