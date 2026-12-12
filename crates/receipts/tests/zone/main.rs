mod git_support;
mod support;

/// `publish_fixture` is test-only in the library, so its source is included here, with the `crate::` paths it uses.
#[path = "../../src/store"]
mod store {
    mod publish_fixture;
    pub(crate) use publish_fixture::publish_fixture;
    pub use receipts::{PublishError, Published, Store};
}
mod receipt {
    pub use receipts::{read_full_receipt_file, seal_full_receipt, seal_full_receipt_built, RunScope, SealedReceipt};
}
mod build {
    pub use receipts::signature_valid;
}

/// Every test here is named under `integration::`, so receipts-zone's one filter (crates/receipts/jin.toml) keeps
/// them with the library's `*_integration` modules and leaves the library's unit tests out. `#[path = "."]` keeps
/// the files in this folder. The helpers above stay at the root, where the tests reach them as `crate::`.
#[path = "."]
mod integration {
    mod base_receipt_at_narrowed;
    mod build_signature;
    mod check_folder_candidates;
    mod changed_files_since;
    mod commit_receipt_unreadable;
    mod disputed_tests_at_commit;
    mod disputed_tests_in_folder;
    mod failed_name_round_trip;
    mod write_back_narrowed_locked;
    mod cover_globs;
    mod reach_flow;
    mod reach_never_whole;
    mod rekey_on_change;
    mod refused_store_copy;
    mod store_from_pull;
    mod store_index_incremental;
    mod run_in_repo_folder;
    mod proof_at_commit;
    mod proven_read_once;
    mod public_folder_helpers;
    mod secret_test_name;
    mod share_steps_killed;
    mod killed_write;
    mod keep_same_key;
    mod key_ignores_receipts;
    mod long_check_id;
    mod log_changed;
    mod name_mismatch;
    #[cfg(unix)]
    mod nested_run;
    mod only_receipt_store;
    mod receipts_local;
    mod receipt_without_files;
    mod outside_answer;
    mod caller_env;
    mod store_rebuild;
    mod store_sweep_report;
    mod test_times_round_trip;
    mod two_callers;
    mod answered_load_writes_nothing;
}
