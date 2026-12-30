use cjin_cases::JinConfig;

#[derive(Debug)]
pub struct SettingsFile {
    pub config: JinConfig,
    pub name: &'static str,
}
