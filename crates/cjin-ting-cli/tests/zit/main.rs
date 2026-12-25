// codechi:test zit
#[path = "../common/mod.rs"]
#[allow(dead_code)]
mod common;
#[cfg(unix)]
#[path = "../common/grep_harness.rs"]
#[allow(dead_code)]
mod grep_harness;
mod all_read;
mod await_ready;
mod await_ready_late;
mod await_silent;
mod behind;
mod check_fresh_until_a_failed_checkpoint_during_a_listing_catch_up_is_failed;
mod check_fresh_until_a_later_question_deadline_ends_the_running_sync;
mod check_fresh_until_a_left_out_checkpoint_past_the_end_starts_no_sync;
mod check_fresh_until_a_listing_stops_at_within;
mod check_fresh_until_a_listing_that_synced_still_gets_the_one_index;
mod check_fresh_until_a_second_check_fresh_after_catching_up_does_not_sync_again;
mod check_fresh_until_a_second_wait_starts_no_second_index;
mod check_fresh_until_a_stale_test_listing_after_catching_up_does_not_sync_again;
mod check_fresh_until_an_index_longer_than_the_window_is_not_cut_at_the_window_end;
mod check_fresh_until_an_index_then_a_stale_answer_starts_no_sync;
mod check_fresh_until_await_ready_with_a_past_deadline_starts_no_sync;
mod check_fresh_until_check_fresh_after_a_sync_reads_the_reindex_part;
mod check_fresh_until_check_fresh_after_the_window_starts_the_one_index_under_until;
mod check_fresh_until_check_fresh_on_a_reindex_after_a_sync_starts_one_index;
mod check_fresh_until_reindex;
mod declared_nested;
mod exited_before_bound;
mod grep_split;
mod grep_split_cut;
mod grep_split_window;
mod grep_unlistable;
mod index_state_failed;
mod left_out;
mod old_ting_wait;
mod status_other_folder;
mod sync_deadline;
mod tests_stale;
mod within_cut;
