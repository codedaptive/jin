use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

use crate::slot::Slot;

static SLOTS: [Slot; 64] = [const {
    Slot { key: AtomicUsize::new(0), folder: AtomicPtr::new(std::ptr::null_mut()) }
}; 64];

pub(crate) fn spawn_folders(key: usize, claim: bool) -> Option<&'static Slot> {
    if key == 0 {
        return None;
    }
    let existing = SLOTS.iter().find(|slot| slot.key.load(Ordering::Acquire) == key);
    if existing.is_some() || !claim {
        return existing;
    }
    SLOTS.iter().find(|slot| slot.key.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok())
}
