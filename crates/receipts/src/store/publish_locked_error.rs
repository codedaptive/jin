use std::io;

use super::PublishError;

/// Why `Store::publish_staged_locked` kept nothing.
#[derive(Debug)]
pub enum PublishLockedError {
    /// The folder's run lock (`Store::lock_path`) could not be taken.
    Folder(io::Error),
    /// The check's lock (`Store::check_lock_path`) could not be taken.
    Check(io::Error),
    /// Not returned: the store's index read again under the locks (`Store::refresh`) gives no error.
    Refresh(io::Error),
    /// `Store::publish_staged` refused the receipt or failed.
    Publish(PublishError),
}
