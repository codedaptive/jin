use std::io;

use crate::receipt::ID_DIGITS;

use super::layout::LOGS;
use super::Store;

impl Store {
    /// The log this machine kept for receipt `id`: the whole of `.tensile/logs/<id>.log` (spec s7, the store
    /// keeps each run's log). `None` when there is no log here, since logs stay on the machine that ran the
    /// check, and when `id` is not a receipt id's form. The id comes from a user's command line, so its form is
    /// checked before any path is built: a malformed id (empty, a `/` or `..`, NUL, uppercase, the wrong length)
    /// is never joined into a path and cannot reach a file outside `logs/`. Any other failure to read is an error.
    pub fn log(&self, id: &str) -> io::Result<Option<Vec<u8>>> {
        if !is_receipt_id(id) {
            return Ok(None);
        }
        match std::fs::read(self.base.join(LOGS).join(format!("{id}.log"))) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// Whether `id` has a receipt id's form: exactly `ID_DIGITS` (16) lowercase hex digits, as `id_of_text`
/// writes them.
fn is_receipt_id(id: &str) -> bool {
    id.len() == ID_DIGITS && id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
