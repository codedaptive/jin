// codechi:test rit
#[path = "../support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "../support/commit_all.rs"]
mod commit_all;
#[cfg(unix)]
#[path = "../support/file_bytes.rs"]
mod file_bytes;
#[path = "../support/fixture.rs"]
mod fixture;
#[path = "../support/fixture_store.rs"]
mod fixture_store;
#[path = "../support/forget.rs"]
mod forget;
#[path = "../support/forget_command.rs"]
mod forget_command;
#[path = "../support/forget_repo.rs"]
mod forget_repo;
#[path = "../support/init_command.rs"]
mod init_command;
#[path = "../support/prove.rs"]
mod prove;
#[path = "../support/ready_ting.rs"]
mod ready_ting;
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[path = "../support/seed.rs"]
mod seed;
#[path = "../support/throwaway_repo.rs"]
mod throwaway_repo;
#[path = "../support/write.rs"]
mod write;

mod base;
mod base_cache;
mod conditions;
mod left_out;
mod limits;
mod new_test;
mod prove_prune;
mod scripts;
mod init;
mod within;
mod json;
