mod git_support;
mod support;

/// Every test here is named under `integration::`, so receipts-zone's one filter (crates/receipts/jin.toml) keeps
/// them with the library's `*_integration` modules and leaves the library's unit tests out. `#[path = "."]` keeps
/// the files in this folder. The helpers above stay at the root, where the tests reach them as `crate::`.
#[path = "."]
mod integration {
    mod base_receipt_at_narrowed;
    mod build_signature;
    mod check_folder_candidates;
    mod commit_receipt_unreadable;
    mod disputed_tests_at_commit;
    mod disputed_tests_in_folder;
    mod failed_name_round_trip;
    mod write_back_narrowed_locked;
    mod write_back_reach_narrowed_locked;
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
    mod only_receipt_store;
    mod outside_answer;
    mod store_rebuild;
    mod store_sweep_report;
    mod two_callers;
}
