use std::path::PathBuf;

use super::{is_racy, FileStamp, StoreIndex};

/// Whether `update_directory` would keep every file of `previous` for `listing` (every directory receipt file now, in
/// path order, with its stamp) and read none: the same paths in the same order, each with a stamp equal to the one
/// kept and not racy against `previous.built_at_ns` (`is_racy`), and `previous`'s `Ok` files one to one with its
/// receipts in the directory, as `update_directory` needs to pair each file with its receipt.
pub(super) fn all_kept(previous: &StoreIndex, listing: &[(PathBuf, Option<FileStamp>)]) -> bool {
    let oks = previous.files.iter().filter(|file| file.outcome.is_ok()).count();
    let in_directory = previous.receipts.iter().filter(|stored| stored.in_directory).count();
    oks == in_directory
        && previous.files.len() == listing.len()
        && previous.files.iter().zip(listing).all(|(file, (path, stamp))| {
            file.path == *path
                && stamp.is_some_and(|stamp| file.stamp == Some(stamp) && !is_racy(&stamp, previous.built_at_ns))
        })
}
