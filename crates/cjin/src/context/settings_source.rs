use cjin_cases::JinConfig;
use std::path::PathBuf;

pub(crate) struct SettingsSource {
    pub path: PathBuf,
    pub name: PathBuf,
    pub folder: Option<PathBuf>,
    pub config: Option<JinConfig>,
    pub table: toml::Table,
    pub text: Option<String>,
}
