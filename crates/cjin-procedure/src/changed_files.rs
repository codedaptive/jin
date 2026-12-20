use crate::scope::Scope;
use std::collections::BTreeSet;

pub(crate) fn changed_files(scope: &Scope) -> BTreeSet<&str> {
    scope.moved.iter().chain(scope.changed.values().flat_map(|changed| &changed.files)).map(String::as_str).collect()
}
