//! Validation, the heap of a folder read and of runs with large logs.
//! On every platform: `folder_read_memory` (one folder read of a repository holding a 50 MiB file, then
//! `covered_code_in` for 50 checks, peaks under 5 MiB of heap and holds under 5 MiB of file bytes, by git's ids),
//! `reproduce_real_proxy` (a check that runs the machine's real cargo, a rustup proxy where installed) and the
//! counting allocator (`counting_alloc`, this target's global allocator; `peak_during` reads its peak).
//! Unix only: `folder_read_fallback_memory`, the same limits by the no-id fallback (`uncommitted_paths` fails on a
//! dangling link, so each file's id is streamed), since it needs a dangling symlink;
//! `run_log_memory` (runs of cargo, go, pytest and junit with logs of over 200 MiB peak under 50 MiB of heap), since
//! its producers are sh and awk scripts.

// run_check's shared support, of which this target uses only `check`, `shell` and `TempDir`.
#[path = "../run_check/support.rs"]
#[allow(dead_code)]
mod support;

mod folder_read_memory;
mod folder_read_fallback_memory;
#[cfg(unix)]
mod run_log_memory;
mod reproduce_real_proxy;
mod counting_alloc;
mod peak_during;

#[global_allocator]
static ALLOCATOR: counting_alloc::CountingAlloc = counting_alloc::CountingAlloc;
