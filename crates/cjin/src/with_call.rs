use cjin_store::{CallKind, CallStart, History};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn with_call<H: History + ?Sized, T>(
    db: &H,
    kind: Option<CallKind>,
    folder: &Path,
    commit: impl FnOnce() -> Result<Option<String>, String>,
    body: impl FnOnce(&H) -> Result<T, String>,
) -> (Result<T, String>, Option<String>) {
    let Some(kind) = kind else { return (body(db), None) };
    let started = commit()
        .and_then(|commit| call_start(kind, folder, commit))
        .and_then(|start| db.start_call(&start).map_err(start_failed));
    if let Err(error) = started {
        return (Err(error), None);
    }
    let result = body(db);
    (result, db.close_call(None).err().map(|e| format!("call not closed: {e}")))
}

fn start_failed(error: String) -> String {
    crate::store_not_ready::store_not_ready(&format!(
        "{}{}", cjin_cases::STORE_NOT_READY_NOTHING_RUN, crate::unusable_reason::unusable_reason(&error)
    ))
}

fn call_start(kind: CallKind, folder: &Path, commit: Option<String>) -> Result<CallStart, String> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| format!("4:clock: {e}"))?;
    Ok(CallStart {
        pid: std::process::id(),
        started_ms: i64::try_from(since.as_millis()).map_err(|e| format!("4:clock: {e}"))?,
        folder: folder.to_path_buf(),
        commit,
        kind,
    })
}
