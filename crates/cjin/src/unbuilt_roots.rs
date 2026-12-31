use std::collections::BTreeSet;

pub(crate) fn unbuilt_roots(config: &cjin_cases::JinConfig, failed: &crate::context::FailedRoots) -> BTreeSet<String> {
    let listed = || {
        config.runners.iter().filter(|runner| runner.kind == "cargo")
            .flat_map(|runner| runner.roots.iter().map(|root| (runner.name.clone(), root.path.clone())))
    };
    let built: BTreeSet<String> = listed().filter(|key| !failed.contains_key(key)).map(|(_, path)| path).collect();
    listed().map(|(_, path)| path).filter(|path| !built.contains(path)).collect()
}
