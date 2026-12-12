mod all_kept;
mod clock_now;
mod directory_part;
mod file_stamp;
mod hold_index_lock;
mod indexed_file;
mod is_racy;
mod load_index;
mod refresh;
mod refused;
mod refused_copies;
mod refused_copy;
mod refused_files;
mod refused_line;
mod replaces_named;
mod same_entries;
mod save_changed_index;
mod save_index;
mod stamp_of;
mod store_index;
mod store_receipts;
mod update_directory;
mod update_index;

use super::{layout, Store};
use all_kept::all_kept;
use clock_now::clock_now;
use directory_part::DirectoryPart;
use file_stamp::FileStamp;
pub(super) use hold_index_lock::hold_index_lock;
use indexed_file::IndexedFile;
use is_racy::is_racy;
pub(super) use load_index::load_index;
pub use refused_copy::RefusedCopy;
use refused_line::refused_line;
use same_entries::same_entries;
use save_index::save_index;
use stamp_of::stamp_of;
pub(super) use store_index::StoreIndex;
use store_receipts::store_receipts;
use update_directory::update_directory;
use update_index::update_index;

#[cfg(test)]
use super::{open_store, publish_fixture, test_reach_receipt, ReceiptsMode};

#[cfg(test)]
mod all_kept_tests;
#[cfg(test)]
#[path = "clock_now_tests.rs"]
mod clock_now_integration;
#[cfg(test)]
mod is_racy_tests;
#[cfg(test)]
#[path = "load_index_tests.rs"]
mod load_index_integration;
#[cfg(test)]
#[path = "refresh_tests.rs"]
mod refresh_integration;
#[cfg(test)]
#[path = "refused_copies_tests.rs"]
mod refused_copies_integration;
#[cfg(test)]
mod refused_copy_tests;
#[cfg(test)]
mod refused_files_tests;
#[cfg(test)]
mod refused_line_tests;
#[cfg(test)]
#[path = "refused_tests.rs"]
mod refused_integration;
#[cfg(test)]
mod replaces_named_tests;
#[cfg(test)]
mod same_entries_tests;
#[cfg(test)]
#[path = "save_changed_index_tests.rs"]
mod save_changed_index_integration;
#[cfg(test)]
#[path = "save_index_tests.rs"]
mod save_index_integration;
#[cfg(test)]
#[path = "stamp_of_tests.rs"]
mod stamp_of_integration;
#[cfg(test)]
mod store_index_tests;
#[cfg(test)]
#[path = "store_index_incremental_tests.rs"]
mod store_index_incremental_integration;
#[cfg(test)]
#[path = "store_receipts_tests.rs"]
mod store_receipts_integration;
#[cfg(test)]
mod update_directory_tests;
#[cfg(test)]
#[path = "update_index_tests.rs"]
mod update_index_integration;
