use super::config_fault;
use super::config_text::text_at;
use super::settings_source::SettingsSource;
use ccutillib::config_file::{ConfigFile, Error};
use cjin_config::{settings_from_named, settings_from_places, PlaceRead};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn read_settings(top: &Path, may_create: bool) -> Result<SettingsSource, String> {
    match std::env::var_os("CJIN_CONFIG").filter(|value| !value.is_empty()) {
        Some(value) => named_source(PathBuf::from(value), may_create),
        None => placed_source(top),
    }
}

fn named_source(path: PathBuf, may_create: bool) -> Result<SettingsSource, String> {
    let read = text_place(&path);
    let text = text_of(&read);
    let config = match read {
        PlaceRead::Absent if may_create => None,
        read => Some(settings_from_named(read, &path)?),
    };
    let table = table_of(text.as_deref(), &path)?;
    Ok(SettingsSource { name: path.clone(), path, folder: None, config, table, text })
}

fn placed_source(top: &Path) -> Result<SettingsSource, String> {
    let chi = ConfigFile::new(top, "jin").map_err(|e| config_fault(format!(".code-chi/jin.toml: {e}")))?;
    let code_chi = code_chi_place(&chi);
    let code_chi_table = match &code_chi {
        PlaceRead::Table(table) => Some(table.clone()),
        _ => None,
    };
    let legacy_path = top.join("jin.toml");
    let legacy = text_place(&legacy_path);
    let text = text_of(&legacy);
    let Some(found) = settings_from_places(code_chi, legacy)? else {
        return Ok(SettingsSource {
            path: chi.path().to_path_buf(),
            name: chi.path().strip_prefix(top).unwrap_or(chi.path()).to_path_buf(),
            folder: chi.path().parent().map(Path::to_path_buf),
            config: None,
            table: toml::Table::new(),
            text: None,
        });
    };
    let name = PathBuf::from(found.name);
    let (path, table) = match code_chi_table {
        Some(table) => (chi.path().to_path_buf(), table),
        None => (legacy_path, table_of(text.as_deref(), &name)?),
    };
    Ok(SettingsSource { path, name, folder: None, config: Some(found.config), table, text })
}

fn code_chi_place(chi: &ConfigFile) -> PlaceRead {
    match chi.read::<toml::Table>() {
        Ok(Some(table)) => PlaceRead::Table(table),
        Ok(None) => PlaceRead::Absent,
        Err(failed @ Error::Decode(_)) => PlaceRead::Undecodable { error: failed.to_string() },
        Err(failed) => {
            let kind = match &failed {
                Error::Io(io) => io.kind(),
                _ => ErrorKind::Other,
            };
            PlaceRead::Unreadable { kind, error: failed.to_string() }
        }
    }
}

fn text_place(path: &Path) -> PlaceRead {
    match text_at(path) {
        Ok(Some(text)) => PlaceRead::Text(text),
        Ok(None) => PlaceRead::Absent,
        Err(error) => PlaceRead::Unreadable { kind: ErrorKind::Other, error },
    }
}

fn text_of(read: &PlaceRead) -> Option<String> {
    match read {
        PlaceRead::Text(text) => Some(text.clone()),
        _ => None,
    }
}

fn table_of(text: Option<&str>, name: &Path) -> Result<toml::Table, String> {
    toml::from_str(text.unwrap_or_default()).map_err(|e| config_fault(format!("{}: {e}", name.display())))
}
