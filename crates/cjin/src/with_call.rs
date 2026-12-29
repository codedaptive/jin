use crate::store_call::StoreCall;
use crate::store_not_ready_nothing_run::store_not_ready_nothing_run;
use cjin_runner::RunFault;
use cjin_store::{CallKind, CallStart, History};
use read_regular::PathKind;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn with_call<T>(
    db: &dyn History,
    call: &StoreCall,
    kind: Option<CallKind>,
    folder: &Path,
    commit: impl FnOnce() -> Result<Option<String>, RunFault>,
    body: impl FnOnce() -> Result<T, RunFault>,
) -> (Result<T, RunFault>, Vec<String>) {
    let mut lines = Vec::new();
    let result = match kind {
        None => body(),
        Some(kind) => commit()
            .and_then(|commit| call_start(kind, folder, commit))
            .and_then(|start| db.start_call(&start).map_err(|e| store_not_ready_nothing_run(&e).into()))
            .and_then(|()| {
                let result = body();
                lines.extend(db.close_call(None).err().map(|e| format!("call not closed: {e}")));
                result
            }),
    };
    lines.extend(call.unread_findings(db.unread_calls()));
    (result, lines)
}

fn call_start(kind: CallKind, folder: &Path, commit: Option<String>) -> Result<CallStart, RunFault> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| format!("4:clock: {e}"))?;
    Ok(CallStart {
        pid: std::process::id(),
        started_ms: i64::try_from(since.as_millis()).map_err(|e| format!("4:clock: {e}"))?,
        folder: plain_path::canonical(folder, |e| PathKind::from(e) == PathKind::Absent)
            .unwrap_or_else(|_| folder.to_path_buf()),
        commit,
        kind,
    })
}
