use std::ffi::CString;
use std::sync::atomic::{AtomicPtr, AtomicUsize};

pub(crate) struct Slot {
    pub(crate) key: AtomicUsize,
    pub(crate) folder: AtomicPtr<CString>,
}
