mod parse_boot_time;
mod parse_proc_start;
mod parse_proc_stat;
#[cfg(target_os = "linux")]
pub(crate) use parse_boot_time::parse_boot_time;
#[cfg(target_os = "linux")]
pub(crate) use parse_proc_start::parse_proc_start;
mod parse_stat_cpu;
#[cfg(target_os = "linux")]
pub(crate) mod read_process_table;
#[cfg(target_os = "linux")]
pub(crate) mod read_stat_cpu;

#[cfg(test)]
mod parse_boot_time_tests;
#[cfg(test)]
mod parse_proc_start_tests;
#[cfg(test)]
mod parse_proc_stat_tests;
#[cfg(test)]
mod parse_stat_cpu_tests;
