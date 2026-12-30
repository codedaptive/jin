use crate::context::{config_fault, config_text, read_settings, SettingsSource};
use crate::verbs::init_replace::init_replace;
use cjin_cases::{JinConfig, ZoneConfig};
use cjin_config::{config_from_table, LEVELS_LINE};
use cjin_runner::RunFault;
use cjin_zonemap::zone_tables;
use std::path::Path;

#[cfg(test)]
#[path = "init_settings_tests.rs"]
mod tests;

pub(super) struct InitSettings {
    source: SettingsSource,
    first_read: Option<String>,
    pending: Option<String>,
    fragment: String,
}

impl InitSettings {
    pub(super) fn open(top: &Path, may_create: bool) -> Result<Self, String> {
        Ok(Self { source: read_settings(top, may_create)?, first_read: None, pending: None, fragment: String::new() })
    }

    pub(super) fn name(&self) -> &Path {
        &self.source.name
    }

    pub(super) fn config(&self) -> Option<JinConfig> {
        self.source.config.clone()
    }

    pub(super) fn create(&mut self, text: String) -> Result<JinConfig, String> {
        let expected = self.parse(&text)?;
        self.stage(text, expected)
    }

    pub(super) fn add_levels(&mut self) -> Result<Vec<String>, String> {
        let text = self.edit_text()?;
        let mut expected = self.source.table.clone();
        expected.extend(self.parse(LEVELS_LINE)?);
        Ok(self.stage(format!("{LEVELS_LINE}\n{text}"), expected)?.levels)
    }

    pub(super) fn add_zones(&mut self, zones: &[ZoneConfig], undeclared: bool) -> Result<Vec<ZoneConfig>, String> {
        let tables = zone_tables(zones);
        let mut table = self.source.table.clone();
        table.extend(self.parse(&tables)?);
        let added = self.checked(table.clone())?.zones;
        if !undeclared {
            let mut text = self.edit_text()?;
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&tables);
            self.stage(text, table)?;
            self.fragment = tables;
        }
        Ok(added)
    }

    pub(super) fn add_paths(&mut self, placed: &[(String, String)]) -> Option<Vec<ZoneConfig>> {
        let base = self.pending.as_deref()?.strip_suffix(self.fragment.as_str())?;
        let fragment = cjin_zonemap::add_paths(&self.fragment, placed)?;
        let text = format!("{base}{fragment}");
        let mut expected = self.source.table.clone();
        expected.extend(self.parse(&fragment).ok()?);
        self.stage(text, expected).ok().map(|config| config.zones)
    }

    pub(super) fn publish(&self) -> Result<(), RunFault> {
        let Some(text) = &self.pending else { return Ok(()) };
        if let Some(folder) = &self.source.folder {
            std::fs::create_dir_all(folder).map_err(|e| format!("4:{}: {e}", folder.display()))?;
        }
        let create_only = self.source.config.is_none();
        init_replace(&self.source.path, text, create_only, self.first_read.as_deref(), &cjin_runner::stop_requested)
    }

    fn edit_text(&mut self) -> Result<String, String> {
        if let Some(text) = &self.pending {
            return Ok(text.clone());
        }
        if let Some(text) = &self.source.text {
            return Ok(text.clone());
        }
        let text = config_text(&self.source.path)?.ok_or_else(|| self.changed())?;
        self.first_read = Some(text.clone());
        Ok(text)
    }

    fn stage(&mut self, text: String, expected: toml::Table) -> Result<JinConfig, String> {
        if self.parse(&text)? != expected {
            return Err(self.changed());
        }
        let config = self.checked(expected.clone())?;
        self.pending = Some(text);
        self.source.table = expected;
        Ok(config)
    }

    fn changed(&self) -> String {
        format!("4:{}: it changed or was removed after cjin init read it, so nothing was written; look at what is there, \
            then run cjin init again.", self.source.name.display())
    }

    fn parse(&self, text: &str) -> Result<toml::Table, String> {
        toml::from_str(text).map_err(|e| config_fault(format!("{}: {e}", self.source.name.display())))
    }

    fn checked(&self, table: toml::Table) -> Result<JinConfig, String> {
        config_from_table(table, &self.source.name)
    }
}
