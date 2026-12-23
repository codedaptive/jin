use crate::held_here::held_here;
use crate::scope::Scope;

pub(crate) fn unheld_files(scope: &Scope, id: &str, level: &str) -> Vec<String> {
    scope.moved.iter().filter(|file| {
        if scope.declared.contains_key(*file) {
            return held_here(scope, id, level, file, file);
        }
        crate::pick_undeclared::pick_undeclared(scope, id, level, file)
    }).cloned().collect()
}
