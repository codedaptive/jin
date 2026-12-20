pub(super) fn doc_env(mut env: Vec<(String, String)>, keep: &[String], lookup: impl Fn(&str) -> Option<String>)
    -> Vec<(String, String)> {
    for key in keep {
        if env.iter().any(|(name, _)| name == key) {
            continue;
        }
        if let Some(value) = lookup(key) {
            env.push((key.clone(), value));
        }
    }
    env
}
