// codechi:test zut
use crate::{guard_contract, ChecksPassed, Guard};
use std::sync::atomic::{AtomicBool, Ordering};

struct Flag {
    passed: AtomicBool,
    alternates: bool,
}

impl Guard for Flag {
    fn passed(&self) -> bool {
        if self.alternates {
            return self.passed.fetch_xor(true, Ordering::SeqCst);
        }
        self.passed.load(Ordering::SeqCst)
    }
}

#[test]
fn the_stand_in_keeps_the_guard_contract() {
    assert_eq!(guard_contract(&ChecksPassed, &|| {}, true), Ok(()));
}

#[test]
fn guard_contract_accepts_a_guard_that_settles_to_passed_and_refuses_one_that_changes() {
    for (name, starts, settles_to, alternates, starts_passed, keeps) in [
        ("settle sets passed", false, true, false, false, true),
        ("passed before its checks ran", true, true, false, false, false),
        ("flips back after settle", true, false, false, true, false),
        ("never passes", false, false, false, false, false),
        ("alternates on each read", false, false, true, false, false),
    ] {
        let guard = Flag { passed: AtomicBool::new(starts), alternates };
        let settle = || {
            if !alternates {
                guard.passed.store(settles_to, Ordering::SeqCst);
            }
        };
        let result = guard_contract(&guard, &settle, starts_passed);
        assert_eq!(result.is_ok(), keeps, "{name}: {result:?}");
    }
}
