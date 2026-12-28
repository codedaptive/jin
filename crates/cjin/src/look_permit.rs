use crate::checks_guard::ChecksGuard;
use cjin_runner::{Allowance, Budget, Permit};
use std::sync::{atomic::AtomicBool, OnceLock};
use std::time::Duration;

struct NoRuns;

impl Budget for NoRuns {
    fn fits(&self, _: Duration) -> bool { false }
    fn spend(&self) {}
}

pub(crate) fn look_permit() -> &'static dyn Permit {
    static NEVER: AtomicBool = AtomicBool::new(false);
    static GUARD: ChecksGuard<'static> = ChecksGuard(&NEVER);
    static PERMIT: OnceLock<Allowance<'static>> = OnceLock::new();
    PERMIT.get_or_init(|| Allowance::new(&NoRuns, &GUARD))
}
