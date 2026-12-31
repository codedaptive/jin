use std::path::Path;

pub(crate) struct ReadChecks<'a> {
    pub(crate) declared: &'a dyn Fn(&Path) -> bool,
    pub(crate) absent: &'a dyn Fn(&Path) -> bool,
    pub(crate) unreadable: &'a mut dyn FnMut(&Path, &str) -> bool,
}
