//! moved_results_text: where a run moved an earlier results file, as the report names it (spec s10).
use std::path::Path;

/// `moved` relative to `top`, its parts joined with `/`; a path not under `top` is given whole, as it displays.
/// None when nothing was moved.
pub(crate) fn moved_results_text(moved: Option<&Path>, top: &Path) -> Option<String> {
    let moved = moved?;
    Some(match moved.strip_prefix(top) {
        Ok(relative) => relative.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/"),
        Err(_) => moved.display().to_string(),
    })
}
