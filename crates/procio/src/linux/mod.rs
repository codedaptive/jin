//! linux: reading the process table from /proc on Linux.

mod parse_proc_stat;
#[cfg(target_os = "linux")]
pub(crate) mod read_process_table;

#[cfg(test)]
mod parse_proc_stat_tests;
