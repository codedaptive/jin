use crate::JinConfig;

impl JinConfig {
    pub fn is_shared(&self, zone: &str) -> bool {
        self.shared.contains(zone)
    }
}
