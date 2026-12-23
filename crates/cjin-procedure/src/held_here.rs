use crate::scope::Scope;

pub(crate) fn held_here(scope: &Scope, id: &str, level: &str, file: &str, owner: &str) -> bool {
    scope.owns(id, level, owner) || scope.owns_product(id, level, file)
        || scope.undeclared.contains(owner) && scope.runs_undeclared(id, level, owner)
}
