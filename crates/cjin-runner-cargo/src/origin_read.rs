use super::origin::{Origin, ORIGIN};
use cjin_rows::Row;
use std::{collections::BTreeMap, fs, path::Path};

impl Origin {
    pub(super) fn read(folder: &Path) -> Option<Origin> {
        let text = fs::read_to_string(folder.join(ORIGIN)).ok()?;
        let mut lines = text.lines();
        let commit = lines.next()?;
        let top = lines.next()?;
        let target = lines.next()?;
        let sources = match lines.next() {
            None => None,
            Some(line) => {
                let packages = serde_json::from_str::<BTreeMap<String, Vec<[String; 3]>>>(line).ok()?;
                Some(packages.into_iter().map(|(name, rows)| {
                    (name, rows.into_iter().map(|[kind, name, hash]| Row { kind, name, hash }).collect())
                }).collect())
            }
        };
        if commit.is_empty() || top.is_empty() || target.is_empty() || lines.next().is_some() {
            return None;
        }
        Some(Origin { commit: commit.into(), top: top.into(), target: target.into(), sources })
    }
}
