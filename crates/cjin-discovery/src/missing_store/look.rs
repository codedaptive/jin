use std::cell::Cell;

thread_local! {
    pub(super) static IN_LOOK: Cell<bool> = const { Cell::new(false) };
}

struct Reset(bool);

impl Drop for Reset {
    fn drop(&mut self) {
        IN_LOOK.with(|flag| flag.set(self.0));
    }
}

pub(crate) fn during_look<T>(look: impl FnOnce() -> T) -> T {
    let _reset = Reset(IN_LOOK.with(|flag| flag.replace(true)));
    look()
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
