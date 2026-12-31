use windows_sys::Win32::Foundation::HANDLE;

pub(crate) struct Job(pub(super) HANDLE);

// SAFETY: a job handle is a kernel object handle, usable from any thread; Job only closes it on drop.
unsafe impl Send for Job {}
