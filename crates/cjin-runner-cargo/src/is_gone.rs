use super::CargoBuild;

impl CargoBuild {
    pub(super) fn is_gone(&self, kind: &str, target: &str) -> bool {
        let Some(targets) = &self.targets else { return false };
        let absent = |key: &str| !self.binaries.contains_key(key) && !targets.contains(key);
        kind != "doc" && absent(&format!("{kind}/{target}")) && (kind != "unit" || absent(&format!("bin/{target}")))
    }
}

#[cfg(test)]
#[path = "is_gone_tests.rs"]
mod tests;
