use ccsrv_db::DbError;
use cjin_store::OpenError;

pub(super) fn open_error(error: DbError) -> OpenError {
    match error {
        DbError::Missing(path) => OpenError::Missing(path),
        DbError::Newer { path, found, ours } => OpenError::Newer { path, found, ours },
        DbError::Older { path, found, ours } => OpenError::Older { path, found, ours },
        DbError::NotLocal { path, file_system } => OpenError::NotLocal { path, file_system },
        DbError::Busy(why) => OpenError::Busy(why),
        DbError::Backend(why) => OpenError::Unreadable(why),
    }
}
