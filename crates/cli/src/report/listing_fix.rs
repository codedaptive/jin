//! listing_fix: the fix a check file ccjin cannot tell left out from deleted carries. A constant, no behaviour, so
//! no sibling tests: seam::unknown_check_files_tests and verbs::seam_answer_unreadable_tests cover its uses.

/// The fix of a check file not on disk whose folder's absent paths cannot be listed; `seam_answer` matches it to
/// give those files their own next step.
pub(crate) const LISTING_FIX: &str = "make the listing work (in a jj folder, where jj runs), then run again";
