use crate::cases::Listed;
use crate::selection::Selection;
use crate::why_picked::why_picked;

pub(crate) fn listed_reasons(
    listed: &Listed, picked: &Selection, changed: &[String], answered: bool, holds: &dyn Fn(&[String], &str) -> bool,
) -> Vec<String> {
    let folder = [listed.file.trim_end_matches('/').to_string()];
    let inside = |file: &str| holds(&folder, file);
    let target = listed.file.ends_with('/').then(|| {
        let reason = if answered {
            format!("a file of its test target {} changed or was reached; Ting could not place it in a file", folder[0])
        } else {
            format!("a file its test target {} may be built from changed or was reached; the call was stopped before its runner could say", folder[0])
        };
        (reason, &inside as &dyn Fn(&str) -> bool)
    });
    why_picked(picked, changed, true, &listed.case.id, &listed.file, target)
}
