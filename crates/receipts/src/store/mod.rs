//! The local store `.jin/`: the index, logs, results, local receipts, start marks and the moved results files.
//! Over 150 lines: a bridge that only declares, mounts and re-exports this folder's files.

mod all_kept;
mod changed_files_since;
mod check_lock_path;
mod clear_dead_marks;
mod clear_mark;
mod clock_now;
mod dead_marks;
mod directory_part;
mod disputed_tests_in_folder;
mod file_stamp;
mod full_receipt;
// No test of its own: reached through publish_from and the other index writers; tests/lock/publish_locked.rs runs it,
// and concurrent_parallel_publishes_keep_every_index_entry (tests/lock/run_locked_staged_tests.rs) races eight
// publishes for it.
mod hold_index_lock;
mod indexed_file;
mod is_log_name;
mod is_racy;
mod kept_as_shared;
mod is_receipt_id;
mod keep_digests;
mod kept_digests;
mod layout;
mod listed_test_names;
mod load_index;
mod lock_path;
mod log;
mod mark_start;
mod moved_at_ms;
mod moved_results;
mod named_lists;
mod old_enough;
mod open_store;
mod open_store_mode;
mod publish_error;
// Tested through its public form, `publish_staged`.
mod publish_from;
// Tested through `publish_staged_locked`, in tests/lock/publish_locked.rs.
mod publish_locked_error;
mod publish_staged;
// Tested through its public form, in tests/lock.
mod publish_staged_locked;
mod published;
mod receipt;
mod receipt_folder;
mod receipts;
mod receipts_mode;
mod refresh;
mod refused;
mod refused_copies;
mod refused_copy;
mod refused_files;
mod refused_line;
mod remove_agreeing;
mod remove_agreeing_locked_parallel;
mod remove_if_present;
mod remove_orphan_scopes;
mod remove_unnamed_lists;
mod replaced_on_platform;
mod replaces_named;
mod results;
mod same_entries;
mod save_changed_index;
mod save_index;
mod share_receipt;
mod source_side;
mod stamp_of;
mod stage_log_error;
mod stage_log_path;
mod staged_log;
mod start_mark;
// The file is named after the type it holds; the module of that name is allowed.
#[allow(clippy::module_inception)]
mod store;
mod store_check_dir;
mod store_dir;
mod store_index;
mod store_receipts;
mod store_side;
mod sweep_failure;
mod sweep_report;
mod swept;
mod test_names;
mod unfinished;
mod unnamed_lists;
mod update_directory;
mod update_index;
mod write_back_narrowed_locked_parallel;
mod write_back_when;

use all_kept::all_kept;
use clock_now::clock_now;
use dead_marks::dead_marks;
use directory_part::DirectoryPart;
use file_stamp::FileStamp;
use hold_index_lock::hold_index_lock;
use indexed_file::IndexedFile;
use is_log_name::is_log_name;
use is_racy::is_racy;
use is_receipt_id::is_receipt_id;
pub(crate) use kept_as_shared::kept_as_shared;
pub use layout::{MOVED_RESULTS, STORE_DIR};
use load_index::load_index;
use moved_at_ms::moved_at_ms;
use named_lists::named_lists;
use old_enough::old_enough;
pub use open_store::open_store;
pub use open_store_mode::open_store_mode;
pub use publish_error::PublishError;
pub use publish_locked_error::PublishLockedError;
pub use published::Published;
pub use receipts_mode::ReceiptsMode;
pub use refused_copy::RefusedCopy;
use refused_line::refused_line;
use remove_if_present::remove_if_present;
use remove_orphan_scopes::remove_orphan_scopes;
use remove_unnamed_lists::remove_unnamed_lists;
use same_entries::same_entries;
use save_index::save_index;
use share_receipt::share_receipt;
use source_side::SourceSide;
use stamp_of::stamp_of;
pub use stage_log_error::StageLogError;
pub use staged_log::StagedLog;
pub use start_mark::StartMark;
pub use store::Store;
use store_check_dir::store_check_dir;
use store_index::StoreIndex;
use store_receipts::store_receipts;
use store_side::StoreSide;
pub use sweep_failure::SweepFailure;
pub use swept::Swept;
use unnamed_lists::unnamed_lists;
use update_directory::update_directory;
use update_index::update_index;
#[cfg(test)]
mod publish_fixture;
#[cfg(test)]
pub(crate) use publish_fixture::publish_fixture;
#[cfg(test)]
mod test_reach_receipt;
#[cfg(test)]
use test_reach_receipt::test_reach_receipt;

// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
mod all_kept_tests;
#[cfg(test)]
#[path = "changed_files_since_tests.rs"]
mod changed_files_since_integration;
#[cfg(test)]
#[path = "clear_dead_marks_tests.rs"]
mod clear_dead_marks_integration;
#[cfg(test)]
#[path = "clear_mark_tests.rs"]
mod clear_mark_integration;
#[cfg(test)]
#[path = "clock_now_tests.rs"]
mod clock_now_integration;
#[cfg(test)]
#[path = "dead_marks_tests.rs"]
mod dead_marks_integration;
#[cfg(test)]
#[path = "full_receipt_tests.rs"]
mod full_receipt_integration;
#[cfg(test)]
mod is_log_name_tests;
#[cfg(test)]
mod is_racy_tests;
#[cfg(test)]
mod is_receipt_id_tests;
#[cfg(test)]
#[path = "keep_digests_tests.rs"]
mod keep_digests_integration;
#[cfg(test)]
#[path = "kept_digests_tests.rs"]
mod kept_digests_integration;
#[cfg(test)]
mod kept_as_shared_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
#[path = "load_index_tests.rs"]
mod load_index_integration;
#[cfg(test)]
mod lock_path_tests;
#[cfg(test)]
#[path = "log_tests.rs"]
mod log_integration;
#[cfg(test)]
#[path = "mark_start_tests.rs"]
mod mark_start_integration;
#[cfg(test)]
mod moved_at_ms_tests;
#[cfg(test)]
mod named_lists_tests;
#[cfg(test)]
mod old_enough_tests;
#[cfg(test)]
#[path = "open_store_tests.rs"]
mod open_store_integration;
#[cfg(test)]
#[path = "open_store_mode_tests.rs"]
mod open_store_mode_integration;
#[cfg(test)]
mod publish_error_tests;
#[cfg(test)]
#[path = "publish_staged_tests.rs"]
mod publish_staged_integration;
#[cfg(test)]
mod published_tests;
#[cfg(test)]
#[path = "receipt_tests.rs"]
mod receipt_integration;
#[cfg(test)]
#[path = "receipts_tests.rs"]
mod receipts_integration;
#[cfg(test)]
mod receipts_mode_tests;
#[cfg(test)]
#[path = "results_tests.rs"]
mod results_integration;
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
#[path = "remove_agreeing_tests.rs"]
mod remove_agreeing_integration;
#[cfg(test)]
#[path = "remove_agreeing_locked_parallel_tests.rs"]
mod remove_agreeing_locked_parallel_integration;
#[cfg(test)]
#[path = "remove_if_present_tests.rs"]
mod remove_if_present_integration;
#[cfg(test)]
#[path = "remove_orphan_scopes_tests.rs"]
mod remove_orphan_scopes_integration;
#[cfg(test)]
#[path = "remove_unnamed_lists_tests.rs"]
mod remove_unnamed_lists_integration;
#[cfg(test)]
#[path = "replaced_on_platform_tests.rs"]
mod replaced_on_platform_integration;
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
#[path = "share_receipt_tests.rs"]
mod share_receipt_integration;
#[cfg(test)]
#[path = "source_side_tests.rs"]
mod source_side_integration;
#[cfg(test)]
mod stage_log_error_tests;
#[cfg(test)]
#[path = "stage_log_path_tests.rs"]
mod stage_log_path_integration;
#[cfg(test)]
#[path = "stamp_of_tests.rs"]
mod stamp_of_integration;
#[cfg(test)]
mod start_mark_tests;
#[cfg(test)]
mod store_check_dir_tests;
#[cfg(test)]
mod store_index_tests;
#[cfg(test)]
#[path = "store_index_incremental_tests.rs"]
mod store_index_incremental_integration;
#[cfg(test)]
#[path = "store_receipts_tests.rs"]
mod store_receipts_integration;
#[cfg(test)]
#[path = "store_side_tests.rs"]
mod store_side_integration;
#[cfg(test)]
#[path = "store_tests.rs"]
mod store_integration;
#[cfg(test)]
#[path = "test_names_tests.rs"]
mod test_names_integration;
#[cfg(test)]
#[path = "unfinished_tests.rs"]
mod unfinished_integration;
#[cfg(test)]
#[path = "unnamed_lists_tests.rs"]
mod unnamed_lists_integration;
#[cfg(test)]
mod update_directory_tests;
#[cfg(test)]
#[path = "update_index_tests.rs"]
mod update_index_integration;
