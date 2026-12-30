use crate::config_from_table::bad_config;
use crate::{settings_from_named, PlaceRead, SettingsFile};
use cjin_cases::ToolFault;
use std::io::ErrorKind;
use std::path::Path;

const CODE_CHI: &str = ".code-chi/jin.toml";
const LEGACY: &str = "jin.toml";

pub fn settings_from_places(code_chi: PlaceRead, legacy: PlaceRead) -> Result<Option<SettingsFile>, String> {
    let code_chi = match code_chi {
        PlaceRead::Unreadable { kind: ErrorKind::NotFound | ErrorKind::NotADirectory, .. } => PlaceRead::Absent,
        other => other,
    };
    let (read, name) = match (code_chi, legacy) {
        (PlaceRead::Absent, PlaceRead::Absent) => return Ok(None),
        (PlaceRead::Absent, legacy) => (legacy, LEGACY),
        (code_chi, PlaceRead::Absent) => (code_chi, CODE_CHI),
        (code_chi, legacy) => return Err(selection_fault(&code_chi, &legacy)),
    };
    settings_from_named(read, Path::new(name)).map(|config| Some(SettingsFile { config, name }))
}

fn selection_fault(code_chi: &PlaceRead, legacy: &PlaceRead) -> String {
    let places = [(CODE_CHI, code_chi), (LEGACY, legacy)];
    let mut lines = Vec::new();
    for (name, read) in places {
        if let PlaceRead::Unreadable { error, .. } | PlaceRead::Undecodable { error } = read {
            lines.push(format!("{name}: {}", error.trim_end()));
        }
    }
    if places.iter().any(|(_, read)| matches!(read, PlaceRead::Unreadable { .. })) {
        return bad_config(&lines.join("\n"));
    }
    lines.insert(0, format!("{CODE_CHI} and {LEGACY} are both present; Jin reads one settings file and picks neither."));
    ToolFault::new("bad-config", "keep one settings file, then run the same command").error(&lines.join("\n"))
}
