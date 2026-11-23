//! glob_problems: the glob items of `covers` that match none of the paths given.
use checks::{Check, Cover, Problem};

/// One problem for each glob item of each check's `covers` list that covers none of `paths` outside the folders no
/// check ever covers, in check order and then item order. A problem is placed at the check's `id`: a check carries no
/// position for its cover items. Path items and the other covers give none.
pub(crate) fn glob_problems(checks: &[Check], paths: &[String]) -> Vec<Problem> {
    let coverable: Vec<&str> = paths.iter().map(String::as_str).filter(|p| !checks::is_never_covered(p)).collect();
    checks
        .iter()
        .flat_map(|check| {
            let items: &[String] = match &check.cover {
                Cover::Paths(items) => items,
                Cover::Repository | Cover::Package(_) => &[],
            };
            items
                .iter()
                .filter(|item| checks::is_cover_glob(item))
                .filter(|item| !coverable.iter().any(|p| checks::cover_item_covers(item, p)))
                .map(move |item| Problem {
                    file: check.file.clone(),
                    line: check.line,
                    col: check.col,
                    what: format!("covers \"{item}\" matches no file"),
                    fix: "check the pattern".to_string(),
                })
        })
        .collect()
}
