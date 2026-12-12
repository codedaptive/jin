mod disputed_tests_in_folder;
mod listed_test_names;
mod named_lists;
mod remove_agreeing;
mod remove_agreeing_locked_parallel;
mod remove_unnamed_lists;
mod test_names;
mod unnamed_lists;

use super::{hold_index_lock, ReceiptsMode, Store};
use named_lists::named_lists;
pub(super) use remove_unnamed_lists::remove_unnamed_lists;
use unnamed_lists::unnamed_lists;

#[cfg(test)]
use super::{open_store, publish_fixture};

#[cfg(test)]
mod named_lists_tests;
#[cfg(test)]
#[path = "remove_agreeing_tests.rs"]
mod remove_agreeing_integration;
#[cfg(test)]
#[path = "remove_agreeing_locked_parallel_tests.rs"]
mod remove_agreeing_locked_parallel_integration;
#[cfg(test)]
#[path = "remove_unnamed_lists_tests.rs"]
mod remove_unnamed_lists_integration;
#[cfg(test)]
#[path = "test_names_tests.rs"]
mod test_names_integration;
#[cfg(test)]
#[path = "unnamed_lists_tests.rs"]
mod unnamed_lists_integration;
