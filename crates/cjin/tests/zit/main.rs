// codechi:test zit
#[allow(dead_code)]
#[path = "../../src/store_call/mod.rs"]
mod store_call;
#[path = "../../src/store_not_ready_nothing_run.rs"]
mod store_not_ready_nothing_run;
#[path = "../../src/unusable_reason.rs"]
mod unusable_reason;
#[path = "../../src/with_call.rs"]
mod with_call;
mod with_call_tests;
#[path = "../support/build_failure.rs"]
mod build_failure;
#[path = "../support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "../support/commit_all.rs"]
mod commit_all;
#[cfg(unix)]
#[path = "../support/fixture.rs"]
mod fixture;
#[cfg(unix)]
#[path = "../support/fixture_store.rs"]
mod fixture_store;
#[cfg(unix)]
#[path = "../support/forget.rs"]
mod forget;
#[cfg(unix)]
#[path = "../support/forget_command.rs"]
mod forget_command;
#[cfg(unix)]
#[path = "../support/forget_repo.rs"]
mod forget_repo;
#[path = "../support/file_bytes.rs"]
mod file_bytes;
#[path = "../support/git_out.rs"]
mod git_out;
#[path = "../support/init_command.rs"]
mod init_command;
#[path = "../support/interpreter.rs"]
mod interpreter;
#[path = "../support/ready_ting.rs"]
mod ready_ting;
#[cfg(unix)]
#[path = "../support/repository.rs"]
mod repository;
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[cfg(unix)]
#[path = "../support/seed.rs"]
mod seed;
#[path = "../support/sparse_repo.rs"]
mod sparse_repo;
#[path = "../support/throwaway_repo.rs"]
mod throwaway_repo;
#[path = "../support/write.rs"]
mod write;

mod bad_base;
mod build_failure_stop;
mod damaged_calls_named;
mod default_base_line;
mod help;
mod init_listed;
mod init_listing_fault;
mod init_stop_fault;
mod init_store_fault_findings;
mod init_ting_fault;
mod init_uncollected_root;
mod init_unkept_root;
mod init_unreadable;
mod init_unread_product;
mod json_closed_reader;
mod json_whole;
mod metadata_stop;
#[cfg(windows)]
mod new_test;
mod no_commit;
mod prove_left_out_root;
mod prove_prunes;
mod prune;
mod pytest_interpreter_note;
mod read_only_calls;
mod read_regular_fifo;
mod rustc_route;
mod rustc_route_windows;
mod saving_calls_prune;
mod set_aside_named;
mod show_by_id;
mod signals;
mod store_not_ready;
mod store_not_used;
mod tests_for_ting;
mod tool_fault_log;
mod tool_folder;
mod watch_tracked_names;
