mod check_lock_path;
mod full_receipt;
mod index;
mod is_receipt_id;
mod kept_as_shared;
mod layout;
mod lock_path;
mod log;
mod marks;
mod moved_results;
mod names;
mod open_store;
mod open_store_mode;
mod publish;
mod receipt;
mod receipt_folder;
mod receipts;
mod receipts_mode;
mod remove_if_present;
mod replaced_on_platform;
mod results;
#[allow(clippy::module_inception)]
mod store;
mod store_dir;
mod sweep;
mod times;
mod tmp_dir;

use index::hold_index_lock;
use is_receipt_id::is_receipt_id;
pub(crate) use kept_as_shared::kept_as_shared;
pub(crate) use layout::{HOLDERS, QUEUE};
pub use layout::{MOVED_RESULTS, STORE_DIR, TMP_DIR};
use index::load_index;
pub use open_store::open_store;
pub use open_store_mode::open_store_mode;
pub use publish::PublishError;
pub use publish::PublishLockedError;
pub use publish::Published;
pub use receipts_mode::ReceiptsMode;
pub use index::RefusedCopy;
use remove_if_present::remove_if_present;
use names::remove_unnamed_lists;
pub use publish::StageLogError;
pub use publish::StagedLog;
pub use marks::StartMark;
pub use store::Store;
use index::StoreIndex;
pub use sweep::SweepFailure;
pub use sweep::Swept;
pub use times::{TestTime, TestTimesError};

#[cfg(test)]
mod publish_fixture;
#[cfg(test)]
pub(crate) use publish_fixture::publish_fixture;
#[cfg(test)]
mod test_reach_receipt;
#[cfg(test)]
use test_reach_receipt::test_reach_receipt;
#[cfg(test)]
#[path = "full_receipt_tests.rs"]
mod full_receipt_integration;
#[cfg(test)]
mod is_receipt_id_tests;
#[cfg(test)]
mod kept_as_shared_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod lock_path_tests;
#[cfg(test)]
#[path = "log_tests.rs"]
mod log_integration;
#[cfg(test)]
#[path = "open_store_tests.rs"]
mod open_store_integration;
#[cfg(test)]
#[path = "open_store_mode_tests.rs"]
mod open_store_mode_integration;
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
#[path = "remove_if_present_tests.rs"]
mod remove_if_present_integration;
#[cfg(test)]
#[path = "replaced_on_platform_tests.rs"]
mod replaced_on_platform_integration;
#[cfg(test)]
#[path = "store_tests.rs"]
mod store_integration;
