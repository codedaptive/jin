use crate::config_from_table::bad_config;
use crate::{config_from_table, PlaceRead};
use cjin_cases::JinConfig;
use std::path::Path;

pub fn settings_from_named(read: PlaceRead, name: &Path) -> Result<JinConfig, String> {
    let file = name.display();
    match read {
        PlaceRead::Absent => Err(bad_config(&format!("{file}: the named settings file is missing"))),
        PlaceRead::Unreadable { error, .. } | PlaceRead::Undecodable { error } => {
            Err(bad_config(&format!("{file}: {}", error.trim_end())))
        }
        PlaceRead::Table(table) => config_from_table(table, name),
        PlaceRead::Text(text) => config_from_table(table_from_text(&text, name)?, name),
    }
}

fn table_from_text(text: &str, name: &Path) -> Result<toml::Table, String> {
    toml::from_str(text)
        .map_err(|e: toml::de::Error| bad_config(&format!("{}: {}", name.display(), e.to_string().trim_end())))
}
