use super::CargoBuild;

impl CargoBuild {
    pub(super) fn is_gone(&self, kind: &str, target: &str) -> bool {
        let absent = |key: &str| !self.binaries.contains_key(key) && !self.targets.contains(key);
        absent(&format!("{kind}/{target}")) && (kind != "unit" || absent(&format!("bin/{target}")))
    }
}
