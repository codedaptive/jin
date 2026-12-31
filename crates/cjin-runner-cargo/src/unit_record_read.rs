use super::{record_path, Path, Row, Trace, UnitRecord};
use serde_json::Value;

impl UnitRecord {
    pub(crate) fn read(image: &Path, unit: &str, artifact: &str) -> Option<Self> {
        let mut data: Value = serde_json::from_slice(&std::fs::read(record_path(image)).ok()?).ok()?;
        if data.as_object()?.len() != 5 || data["unit"] != unit || data["artifact"] != artifact {
            return None;
        }
        let trace = match data["trace"].as_str()? {
            "traced" => Trace::Traced,
            "untraced" => Trace::Untraced,
            _ => return None,
        };
        let rows: Vec<[String; 3]> = serde_json::from_value(data["rows"].take()).ok()?;
        Some(Self {
            unit: unit.into(), artifact: artifact.into(), trace,
            rows: rows.into_iter().map(|[kind, name, hash]| Row { kind, name, hash }).collect(),
            readers: serde_json::from_value(data["readers"].take()).ok()?,
        })
    }
}
