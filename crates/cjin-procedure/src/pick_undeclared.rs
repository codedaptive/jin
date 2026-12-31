use crate::scope::Scope;

pub(crate) fn pick_undeclared(scope: &Scope, id: &str, level: &str, file: &str) -> bool {
    scope.runs_undeclared(id, level, file)
        && (scope.guessed.contains(file) || scope.unread.contains_key(file) || cjin_cases::is_test_module_file(file))
}
