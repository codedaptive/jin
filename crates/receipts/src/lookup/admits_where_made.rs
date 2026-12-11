use crate::receipt::Receipt;

use super::{narrowing_admits, Narrowing};

/// Whether a lookup lets `receipt` answer under `narrowing`, judging a receipt from another platform where it was made.
/// Under `here`, a receipt from another platform than `here`'s is judged as recorded: only its build signature, and a
/// reach receipt's base's, are checked (`narrowing_admits` without `here`, `outside`, `caller_env` or `build`),
/// whatever its build, tools, outside state or caller's values, since its tools and outside inputs cannot be read here,
/// another machine has its own values, and no run here can replace it (spec s8). Any other receipt is judged by
/// `narrowing_admits` whole. Which other platforms reach it is the caller's filter (`on_here_platform` with the check's
/// named platforms). Write-back uses `narrowing_admits`, which refuses another platform under `here`.
pub(crate) fn admits_where_made(receipt: &Receipt, narrowing: &Narrowing) -> bool {
    match &narrowing.here {
        Some(here) if receipt.platform != here.platform => narrowing_admits(
            receipt,
            &Narrowing { here: None, outside: None, caller_env: None, build: None, ..narrowing.clone() },
        ),
        _ => narrowing_admits(receipt, narrowing),
    }
}
