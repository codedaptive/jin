//! check_base: the part of a check's report that comes from its declaration alone.
use crate::report::CheckReport;
use checks::{kind_word, Check, Cover};

/// `c`'s id, kind word and level, and what it covers: the declared paths for `Cover::Paths`, none for the whole
/// repository or a package. Every other field is the default.
pub(crate) fn check_base(c: &Check) -> CheckReport {
    CheckReport {
        id: c.id.clone(),
        kind: kind_word(c.kind).to_string(),
        level: c.level.clone(),
        covers: match &c.cover {
            Cover::Paths(paths) => paths.clone(),
            Cover::Repository | Cover::Package(_) => Vec::new(),
        },
        ..CheckReport::default()
    }
}

