use super::init_listed::Unplaced;
use super::sole_holder::sole_holder;

pub(crate) fn needs_declaring(file: &str, unplaced: &Unplaced, holder_needs_line: &dyn Fn(&String) -> bool) -> bool {
    let Some(tests) = unplaced.get(file) else { return true };
    sole_holder(tests).is_none_or(holder_needs_line)
}
