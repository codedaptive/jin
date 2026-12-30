use super::BuildRecord;
use crate::calls::unmet::Unmet;
use crate::reads::stored::{stored_build, stored_files, Stored};
use crate::support::predicates::{all_eq, keys, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::build_time_after;
use std::time::SystemTime;

impl BuildRecord<'_> {
    pub(crate) fn write(self, store: &dyn RowStore, report: impl FnOnce(Unmet)) -> Result<(), DbError> {
        match self {
            Self::Reads { unit, artifact, reads, stamp } => {
                let which = all_eq("crate_builds", &[("unit", unit), ("artifact", artifact)]);
                let previous = match stored_build(store, &which, unit, artifact, report)? {
                    Stored::Damaged => return Ok(()),
                    Stored::Absent => None,
                    Stored::Readable((_, time)) => Some(time),
                };
                let time = stamp.unwrap_or_else(|| build_time_after(previous.as_deref(), SystemTime::now()));
                let row = values(&[("unit", unit), ("artifact", artifact), ("reads", &reads), ("time", &time)], &[]);
                store.upsert("crate_builds", row, &keys(&["unit", "artifact"])).map_err(Db::kit)?;
            }
            Self::Writes { unit, files } => {
                if let Stored::Damaged = stored_files(store, unit, report)? {
                    return Ok(());
                }
                let row = values(&[("unit", unit), ("files", &files)], &[]);
                store.upsert("build_writes", row, &keys(&["unit"])).map_err(Db::kit)?;
            }
        }
        Ok(())
    }
}
