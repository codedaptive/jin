//! Validation, the heap of a folder read (Orc-Jin #5340, for creator #5336): one folder read of a repository holding
//! a 50 MiB file, then `covered_code_in` for 50 checks, peaks under 5 MiB of heap and holds under 5 MiB of file
//! bytes, both by git's ids (`folder_read_memory`) and by the no-id fallback, where `uncommitted_paths` fails on a
//! dangling link and each file's id is streamed (`folder_read_fallback_memory`).
//! `run_log_memory` checks that runs of cargo, go and junit with logs of over 200 MiB peak under 50 MiB of heap
//! (Orc-Jin #6050).
//! `reproduce_real_proxy` reproduces a check that runs the machine's real cargo (a rustup proxy where installed).
//! The counting allocator (`counting_alloc`) is this target's global allocator; `peak_during` reads its peak.

// run_check's shared support, of which this target uses only `check` and `TempDir`.
#[path = "../run_check/support.rs"]
#[allow(dead_code)]
mod support;

mod folder_read_memory;
mod folder_read_fallback_memory;
#[cfg(unix)]
mod run_log_memory;
#[cfg(unix)]
mod reproduce_real_proxy;
#[cfg(unix)]
mod counting_alloc;
#[cfg(unix)]
mod peak_during;

#[cfg(unix)]
#[global_allocator]
static ALLOCATOR: counting_alloc::CountingAlloc = counting_alloc::CountingAlloc;
