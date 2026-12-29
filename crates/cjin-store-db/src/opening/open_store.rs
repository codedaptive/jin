use super::digest_set_aside::digest_set_aside;
use super::{adopt_first_commit::adopt_first_commit, probe_first_commit::probe_first_commit};
use super::{fate::Fate, known_schema::known_schema};
use crate::calls::unmet::Unmet;
use crate::line::{create_store, next_number, numbered_files};
use super::{new_store_path::new_store_path, open_at::open_at, open_error::open_error, probe::probe};
use crate::Database;
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Deadline, OpenError, SetAside};
use std::path::{Path, PathBuf};

pub fn open_store(state: &Path, name: &str, first_commit: &str, mode: OpenMode) -> Result<Database, OpenError> {
    let mut set_aside = None;
    match (open_selected(state, name, first_commit, mode, &mut set_aside), set_aside) {
        (Ok((db, names)), set_aside) => {
            let database = Database(db, None, Deadline::new(Deadline::DEFAULT), Default::default(), mode, set_aside,
                Default::default(), Default::default(), Default::default());
            database.meet(names);
            Ok(database)
        }
        (Err(error), Some(set_aside)) => Err(OpenError::AfterSetAside { set_aside, error: Box::new(error) }),
        (Err(error), None) => Err(error),
    }
}

fn open_selected(
    state: &Path, name: &str, first_commit: &str, mode: OpenMode, set_aside: &mut Option<SetAside>,
) -> Result<(Db, Vec<Unmet>), OpenError> {
    let path = selected_path(state, name, first_commit, mode, set_aside)?;
    let db = open_at(&path, mode)?;
    let mut names = Vec::new();
    if mode == OpenMode::Write {
        names = adopt_first_commit(&db, &path, name, first_commit)?;
        names.extend(super::digest_env::digest_env(&db).map_err(open_error)?);
    }
    Ok((db, names))
}

fn selected_path(
    state: &Path, name: &str, first_commit: &str, mode: OpenMode, set_aside: &mut Option<SetAside>,
) -> Result<PathBuf, OpenError> {
    loop {
        let mut line = Vec::new();
        let mut passed = None;
        for number in numbered_files(state, name)? {
            let path = new_store_path(state, name, number);
            probe_first_commit(&path, name, first_commit)?;
            let Some(version) = probe(&path)? else { continue };
            line.push(number);
            match known_schema(version) {
                Fate::Unknown => return Err(unknown(&path, version)),
                Fate::Kept => return Ok(path),
                Fate::SetAside => passed = Some((path, version)),
            }
        }
        let new = new_store_path(state, name, next_number(&line));
        match (mode, passed) {
            (OpenMode::ReadOnly, _) => return Err(OpenError::Missing(new)),
            (OpenMode::Write, Some((old, version))) => digest_set_aside(&old, version, &new, set_aside)?,
            (OpenMode::Write, None) => create_store(&new)?,
        }
    }
}

fn unknown(path: &Path, version: i32) -> OpenError {
    OpenError::Unreadable(format!("{} has unknown schema {version}; no Jin writes it", path.display()))
}
