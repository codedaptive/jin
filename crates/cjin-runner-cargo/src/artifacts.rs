use super::{products::Producer, Cargo};
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}};
use super::snapshot::{stamp, Stamp};
use crate::cargo_path;
use plain_path::canonical;

#[path = "register.rs"]
mod register;

#[derive(Default)]
pub(super) struct Artifacts {
    pub(super) unknown: BTreeMap<String, String>,
    pub(super) staged: BTreeMap<PathBuf, super::harness::Harness>,
    pub(super) locks: BTreeMap<PathBuf, Option<String>>,
    pub(super) candidates: BTreeMap<PathBuf, String>,
    pub(super) targets: BTreeSet<PathBuf>,
    pub(super) files: BTreeMap<PathBuf, (Stamp, Producer)>,
}

impl Artifacts {
    pub(super) fn add(&mut self, path: &Path, producer: Producer) -> Result<(), String> {
        let file = cargo_path(path, canonical)?;
        if let Some(before) = stamp(&file) {
            self.files.insert(file, (before, producer));
        }
        Ok(())
    }

    pub(super) fn harness(&self, runner: &Cargo, binary: &Path) -> Result<Option<Vec<cjin_rows::Row>>, String> {
        let Some((stamp, producer)) = self.files.get(&cargo_path(binary, canonical)?) else {
            return Ok(None);
        };
        let mut rows = match producer.stored(runner, &stamp.hash)? {
            Some(rows) => rows,
            None if runner.reads.is_some() => return Ok(None),
            None => Vec::new(),
        };
        rows.extend(producer.linked.iter().cloned());
        Ok(Some(rows))
    }

    pub(super) fn copy(&mut self, binary: &Path, copy: &Path) -> Result<(), String> {
        let Some((original, producer)) = self.files.get(&cargo_path(binary, canonical)?) else {
            return Err(format!("no Cargo output for {}", binary.display()));
        };
        let file = cargo_path(copy, canonical)?;
        let Some(before) = stamp(&file).filter(|s| s.hash == original.hash) else {
            return Err(format!("{} no longer matches {}", copy.display(), binary.display()));
        };
        self.files.insert(file, (before, producer.clone()));
        Ok(())
    }
}
