#[cfg(target_os = "macos")]
pub(crate) mod gone;
mod host_cpu_counters;
#[cfg(target_os = "macos")]
pub(crate) mod pipe_info;
#[cfg(target_os = "macos")]
pub(crate) mod read_holders;
#[cfg(target_os = "macos")]
pub(crate) mod read_host_cpu;
#[cfg(target_os = "macos")]
pub(crate) mod processes;

#[cfg(test)]
mod host_cpu_counters_tests;
