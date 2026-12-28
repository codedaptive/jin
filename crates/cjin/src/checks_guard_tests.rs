// codechi:test zut
use crate::checks_guard::ChecksGuard;
use cjin_runner::{guard_contract, Guard};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

#[test]
fn passed() {
    for settle in [false, true] {
        let flag = AtomicBool::new(false);
        let guard = ChecksGuard(&flag);
        if settle {
            assert_eq!(guard_contract(&guard, &|| flag.store(true, SeqCst), false), Ok(()));
        }
        assert_eq!(guard.passed(), settle, "settle={settle}");
    }
}
