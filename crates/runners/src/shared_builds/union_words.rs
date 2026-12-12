use std::collections::HashSet;

use crate::cargo::CargoTestParts;

pub(crate) fn union_words(parts: &[CargoTestParts]) -> Vec<String> {
    let first = &parts[0];
    let mut words = first.prefix.clone();
    words.extend_from_slice(&first.shared);
    if !first.shared.iter().any(|word| word == "--no-run") {
        words.push("--no-run".into());
    }
    let mut packages = HashSet::new();
    for package in parts.iter().flat_map(|part| &part.packages) {
        if packages.insert(package) {
            words.extend(["-p".into(), package.clone()]);
        }
    }
    if parts.iter().all(|part| !part.targets.is_empty()) {
        let mut targets = HashSet::new();
        for target in parts.iter().flat_map(|part| &part.targets) {
            if targets.insert(target) {
                words.extend_from_slice(target);
            }
        }
    }
    words
}
