use crate::running_build::running_build;
use crate::stopped_after_refusal::stopped_after_refusal;
use crate::store_call::StoreCall;
use crate::finding_line::finding_line;
use crate::untagged::untagged;
use crate::store_not_ready_nothing_run::store_not_ready_nothing_run;
use ccsrv_db::OpenMode;
use cjin_cases::{ToolFault, STORE_NOT_READY};
use cjin_runner::RunFault;
use cjin_store::{OpenError, RunSettlement, Store};
use std::time::Instant;
use store_memory::Memory;

pub(crate) fn run_with<D: Store + RunSettlement + Sync, T>(
    opened: Result<D, OpenError>,
    mode: OpenMode,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync), &(dyn RunSettlement + Sync)) -> Result<T, RunFault>,
) -> Result<T, RunFault> {
    let result = match opened {
        Ok(db) => body(&db, &db),
        Err(OpenError::Missing(_)) if mode == OpenMode::ReadOnly => {
            let memory = Memory::default().with_deadline(call.deadline()).with_build(running_build());
            body(&memory, &memory)
        }
        Err(error) => return Err(failed_open(call, &error).into()),
    };
    match result {
        Err(e) if ToolFault::from_text(e.message()).is_some_and(|fault| fault.reason == STORE_NOT_READY) => {
            Err(match call.refusal() {
                Some(refusal) => ranked(call, &refusal, e.message()).into(),
                None => e,
            })
        }
        Err(e) if call.heard(e.message()) => {
            Err(refusal_ending(call).unwrap_or_else(|| store_not_ready_nothing_run(e.message())).into())
        }
        other => with_refusal(call, other),
    }
}

fn failed_open(call: &StoreCall, error: &OpenError) -> String {
    let ending = store_not_ready_nothing_run(&error.to_string());
    match error.unread_calls() {
        [] => ending,
        unread => named_before(&call.unread_findings(unread.to_vec()).join("\n"), &ending),
    }
}

fn with_refusal<T>(call: &StoreCall, result: Result<T, RunFault>) -> Result<T, RunFault> {
    let Some(ending) = refusal_ending(call) else { return result };
    let Err(fault) = result else { return Err(ending.into()) };
    if matches!(fault, RunFault::Stopped(..)) && !fault.message().starts_with("1:") {
        let refused_at = call.refused_at().unwrap_or_else(Instant::now);
        return Err(stopped_after_refusal(&ending, refused_at, cjin_discovery::work_stopped_at(true), fault));
    }
    Err(match (fault.message().strip_prefix("1:"), &fault) {
        (Some(stop), _) => format!("1:{}\n{stop}", untagged(&ending)),
        (None, RunFault::Failed(text)) if call.refusal().as_deref() != Some(text.as_str()) => named_before(text, &ending),
        (None, _) => ending,
    }
    .into())
}

fn not_ready(call: &StoreCall) -> Option<String> {
    call.why_unusable().map(|reason| store_not_ready_nothing_run(&reason))
}

fn refusal_ending(call: &StoreCall) -> Option<String> {
    let refusal = call.refusal()?;
    Some(match not_ready(call) {
        Some(not_ready) => ranked(call, &refusal, &not_ready),
        None => refusal,
    })
}

fn ranked(call: &StoreCall, refusal: &str, not_ready: &str) -> String {
    if call.refused_first() { named_before(not_ready, refusal) } else { named_before(refusal, not_ready) }
}

fn named_before(named: &str, ending: &str) -> String {
    let findings: String = untagged(named).lines().map(|line| finding_line(line) + "\n").collect();
    format!("4:{findings}{}", untagged(ending))
}

#[cfg(test)]
#[path = "run_with_tests.rs"]
mod tests;
