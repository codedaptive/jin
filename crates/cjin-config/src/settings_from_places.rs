use crate::config_from_table::bad_config;
use crate::{settings_from_named, PlaceRead, SettingsFile};
use cjin_cases::ToolFault;
use std::io::ErrorKind;
use std::path::Path;

const CODE_CHI: &str = ".code-chi/jin.toml";
const LEGACY: &str = "jin.toml";

pub fn settings_from_places(code_chi: PlaceRead, legacy: PlaceRead) -> Result<Option<SettingsFile>, String> {
    let (read, name) = match (absent_when_no_file(code_chi), absent_when_no_file(legacy)) {
        (PlaceRead::Absent, PlaceRead::Absent) => return Ok(None),
        (PlaceRead::Absent, legacy) => (legacy, LEGACY),
        (code_chi, PlaceRead::Absent) => (code_chi, CODE_CHI),
        (code_chi, legacy) => return Err(selection_fault(&code_chi, &legacy)),
    };
    settings_from_named(read, Path::new(name)).map(|config| Some(SettingsFile { config, name }))
}

fn absent_when_no_file(read: PlaceRead) -> PlaceRead {
    match read {
        PlaceRead::Unreadable { kind: ErrorKind::NotFound | ErrorKind::NotADirectory, .. } => PlaceRead::Absent,
        other => other,
    }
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
