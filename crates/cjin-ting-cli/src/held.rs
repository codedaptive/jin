pub(crate) struct Held {
    pub(crate) child: std::process::Child,
    pub(crate) family: cjin_runner::Family,
}

#[cfg(windows)]
// SAFETY: Family holds procio's raw job HANDLE, usable by any process thread; Held moves between threads only through the WATCHED mutex.
unsafe impl Send for Held {}
