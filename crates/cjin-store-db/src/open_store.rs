use super::digest_set_aside::digest_set_aside;
use super::{adopt_first_commit::adopt_first_commit, probe_first_commit::probe_first_commit};
use super::{fate::Fate, known_schema::known_schema};
use super::{new_store_path::new_store_path, open_at::open_at, open_error, probe::probe, store_path, Database};
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Deadline, OpenError, SetAside};
use std::path::Path;

pub fn open_store(state: &Path, name: &str, first_commit: &str, mode: OpenMode) -> Result<Database, OpenError> {
    let mut set_aside = None;
    match (open_selected(state, name, first_commit, mode, &mut set_aside), set_aside) {
        (Ok((db, version)), set_aside) => {
            Ok(Database(db, version, Deadline::new(Deadline::DEFAULT), Default::default(), mode, set_aside, Default::default(), None, Default::default()))
        }
        (Err(error), Some(set_aside)) => Err(OpenError::AfterSetAside { set_aside, error: Box::new(error) }),
        (Err(error), None) => Err(error),
    }
}

fn open_selected(
    state: &Path, name: &str, first_commit: &str, mode: OpenMode, set_aside: &mut Option<SetAside>,
) -> Result<(Db, i32), OpenError> {
    let path = store_path(state, name);
    probe_first_commit(&path, name, first_commit)?;
    let found = probe(&path)?;
    let (path, (db, version)) = match found.map(|n| (n, known_schema(n))) {
        Some((n, Fate::Unknown)) => return Err(unknown(&path, n)),
        Some((n, Fate::SetAside)) => {
            let new = new_store_path(state, name);
            probe_first_commit(&new, name, first_commit)?;
            if mode == OpenMode::Write {
                digest_set_aside(&path, n, &new, set_aside)?;
            }
            let found = probe(&new)?;
            if let Some(n) = found.filter(|&n| known_schema(n) != Fate::Kept) {
                return Err(unknown(&new, n));
            }
            let opened = open_at(&new, found, mode)?;
            (new, opened)
        }
        _ => {
            let opened = open_at(&path, found, mode)?;
            (path, opened)
        }
    };
    if mode == OpenMode::Write {
        adopt_first_commit(&db, &path, name, first_commit)?;
        super::digest_env::digest_env(&db).map_err(open_error)?;
    }
    Ok((db, version))
}

fn unknown(path: &Path, version: i32) -> OpenError {
    OpenError::Unreadable(format!("{} has unknown schema {version}; no Jin writes it", path.display()))
}
