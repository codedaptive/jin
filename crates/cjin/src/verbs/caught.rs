use std::panic::AssertUnwindSafe;

pub(crate) fn caught(run: impl FnOnce() -> i32) -> i32 {
    match std::panic::catch_unwind(AssertUnwindSafe(run)) {
        Ok(code) => code,
        Err(payload) => super::command_error(&super::panic_fault::panic_fault(&*payload).into()),
    }
}
