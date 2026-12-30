use crate::calls::unmet::{unread_stored, Unmet, BUILT_AGAIN, MISSING_BUILD_RECORD};
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::TypedValue::Text;

#[path = "stored_build.rs"]
mod stored_build;
#[path = "stored_files.rs"]
mod stored_files;
pub(super) use stored_build::stored_build;
pub(super) use stored_files::stored_files;

pub(super) enum Stored<T> {
    Absent,
    Damaged,
    Readable(T),
}

fn unread_build(unit: &str, artifact: Option<&str>, reason: &str) -> Unmet {
    let mut key = vec![Some(Text(unit.into()))];
    let (table, name, meaning) = match artifact {
        Some(artifact) => {
            key.push(Some(Text(artifact.into())));
            ("crate_builds", format!("the build of {unit}"), BUILT_AGAIN)
        }
        None => ("build_writes", owner_words("build_writes", unit), MISSING_BUILD_RECORD),
    };
    unread_stored(table, key, &name, meaning, reason)
}
