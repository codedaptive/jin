use super::counting_alloc::{Counts, COUNTS};

struct Measuring;

impl Drop for Measuring {
    fn drop(&mut self) {
        COUNTS.with(|cell| cell.set(Counts::default()));
    }
}

pub fn peak_during<T>(f: impl FnOnce() -> T) -> (T, usize) {
    COUNTS.with(|cell| cell.set(Counts { enabled: true, current: 0, peak: 0 }));
    let measuring = Measuring;
    let result = f();
    let peak = COUNTS.with(|cell| cell.get().peak);
    drop(measuring);
    (result, peak)
}
