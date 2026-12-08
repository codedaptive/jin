//! receipt_read_once: one receipt file's full read answered again, while it is the last one asked, from memory.
use receipts::{FullReceipt, ReceiptFileError};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// The last path read and its whole answer, errors included.
type Slot = Option<(PathBuf, Result<FullReceipt, ReceiptFileError>)>;

/// `read`, with the last path asked and its whole answer, error included, kept: the same path asked again is
/// answered from memory, and another path is read and takes its place. One answer is kept, not one per path, so
/// memory holds at most one receipt however many a `ccjin status` reads: each check asks for its receipts' files
/// one after another, and a receipt file can be megabytes.
pub(crate) fn receipt_read_once<'a>(
    read: &'a dyn Fn(&Path) -> Result<FullReceipt, ReceiptFileError>,
) -> impl Fn(&Path) -> Result<FullReceipt, ReceiptFileError> + 'a {
    let last = RefCell::new(Slot::None);
    move |path| {
        if let Some((known, answer)) = last.borrow().as_ref() {
            if known == path {
                return answer.clone();
            }
        }
        let answer = read(path);
        *last.borrow_mut() = Some((path.to_path_buf(), answer.clone()));
        answer
    }
}
