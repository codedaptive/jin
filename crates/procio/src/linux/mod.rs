mod parse_btime;
mod parse_proc_stat;
mod parse_start;
mod parse_stat_cpu;
mod pipe_inode;
#[cfg(target_os = "linux")]
pub(crate) mod read_holders;
#[cfg(target_os = "linux")]
pub(crate) mod read_process_table;
#[cfg(target_os = "linux")]
pub(crate) mod read_stat_cpu;
#[cfg(target_os = "linux")]
pub(crate) mod start_of;

#[cfg(test)]
mod parse_btime_tests;
#[cfg(test)]
mod parse_proc_stat_tests;
#[cfg(test)]
mod parse_start_tests;
#[cfg(test)]
mod parse_stat_cpu_tests;
#[cfg(test)]
mod pipe_inode_tests;
