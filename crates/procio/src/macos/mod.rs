mod host_cpu_counters;
#[cfg(target_os = "macos")]
pub(crate) mod read_host_cpu;

#[cfg(test)]
mod host_cpu_counters_tests;
