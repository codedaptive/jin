use std::io;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::directory::write_atomic;
use crate::key::ReceiptKey;
use crate::platform::now_ms;

use super::layout::{MARKS, TMP};
use super::{StartMark, Store};

/// Tells apart two marks one process writes in the same millisecond (from two threads).
static NEXT: AtomicU64 = AtomicU64::new(0);

impl Store {
    /// Marks the start of an attempt by this process: `marks/<pid>-<started_ms>-<n>.json` holding a
    /// `StartMark`. Returns its path, for `clear_mark` when the run finishes.
    pub fn mark_start(&self, check_id: &str, key: &ReceiptKey) -> io::Result<PathBuf> {
        let mark = StartMark { check: check_id.to_owned(), key: key.clone(), pid: process::id(), started_ms: now_ms() };
        let name = format!("{}-{}-{}.json", mark.pid, mark.started_ms, NEXT.fetch_add(1, Ordering::Relaxed));
        let path = self.base.join(MARKS).join(name);
        write_atomic(&path, &serde_json::to_vec(&mark)?, &self.base.join(TMP))?;
        Ok(path)
    }
}
