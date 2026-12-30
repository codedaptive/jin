use super::digest_set_aside::digest_set_aside;
use super::{adopt_first_commit::adopt_first_commit, probe_first_commit::probe_first_commit};
use super::{fate::Fate, known_schema::known_schema};
use crate::calls::{meet_unread::merge_unmet, unmet::Unmet};
use crate::line::{create_store, next_number, numbered_files};
use super::{new_store_path::new_store_path, open_at::open_at, open_error::open_error, probe::probe};
use crate::Database;
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Deadline, OpenError, SetAside};
use std::path::{Path, PathBuf};

pub fn open_store(state: &Path, name: &str, first_commit: &str, mode: OpenMode) -> Result<Database, OpenError> {
    let mut set_aside = None;
    let mut notices = Vec::new();
    match open_selected(state, name, first_commit, mode, &mut set_aside, &mut notices) {
        Ok(db) => {
            let database = Database(db, None, Deadline::new(Deadline::DEFAULT), Default::default(), mode, set_aside,
                Default::default(), Default::default(), Default::default(), Default::default());
            database.meet(notices);
            Ok(database)
        }
        Err(error) => {
            let error = match set_aside {
                Some(set_aside) => OpenError::AfterSetAside { set_aside, error: Box::new(error) },
                None => error,
            };
            if notices.is_empty() {
                return Err(error);
            }
            let mut merged = Vec::new();
            merge_unmet(&mut merged, notices);
            Err(OpenError::WithUnread {
                unread: merged.into_iter().map(|notice| notice.unread).collect(),
                error: Box::new(error),
            })
        }
    }
}

fn open_selected(
    state: &Path, name: &str, first_commit: &str, mode: OpenMode, set_aside: &mut Option<SetAside>, notices: &mut Vec<Unmet>,
) -> Result<Db, OpenError> {
    let path = selected_path(state, name, first_commit, mode, set_aside, notices)?;
    let db = open_at(&path, mode)?;
    if mode == OpenMode::Write {
        notices.extend(adopt_first_commit(&db, &path, name, first_commit)?);
        super::digest_env::digest_env(&db, notices).map_err(open_error)?;
    }
    Ok(db)
}

fn selected_path(
    state: &Path, name: &str, first_commit: &str, mode: OpenMode, set_aside: &mut Option<SetAside>, notices: &mut Vec<Unmet>,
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
            (OpenMode::Write, Some((old, version))) => {
                digest_set_aside(&old, version, &new, set_aside, notices)?;
            }
            (OpenMode::Write, None) => create_store(&new)?,
        }
    }
}

fn unknown(path: &Path, version: i32) -> OpenError {
    OpenError::Unreadable(format!("{} has unknown schema {version}; no Jin writes it", path.display()))
}
