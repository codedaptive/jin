use crate::scope::Scope;

pub(crate) fn test_pick(scope: &Scope, file: &str) -> bool {
    file.ends_with('/') || scope.declared.contains_key(file) || scope.guessed.contains(file)
        || scope.undeclared.contains(file) || cjin_cases::is_test_module_file(file)
}
