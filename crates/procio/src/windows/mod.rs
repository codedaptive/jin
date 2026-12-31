#[cfg(windows)]
mod creation_time;
#[cfg(windows)]
pub(crate) mod end_process;
pub(crate) mod filetime_nanos;
#[cfg(windows)]
pub(crate) mod gone;
#[cfg(windows)]
pub(crate) mod job;
#[cfg(windows)]
mod job_assign;
#[cfg(windows)]
mod job_cpu;
pub(crate) mod job_cpu_time;
#[cfg(windows)]
mod job_drop;
#[cfg(windows)]
mod job_start;
#[cfg(windows)]
mod job_release;
#[cfg(windows)]
mod job_terminate;
#[cfg(windows)]
pub(crate) mod new_process_port;
#[cfg(windows)]
mod new_process_port_attach;
#[cfg(windows)]
mod new_process_port_drain;
#[cfg(windows)]
mod new_process_port_drop;
#[cfg(windows)]
pub(crate) mod not_started;
#[cfg(windows)]
pub(crate) mod process_image;
#[cfg(windows)]
pub(crate) mod process_parents;
#[cfg(windows)]
pub(crate) mod process_started;
pub(crate) mod profile_env;
#[cfg(windows)]
pub(crate) mod read_system_times;
#[cfg(windows)]
pub(crate) mod resume_threads;
#[cfg(windows)]
pub(crate) mod seal_std_handles;
mod system_times_busy;
#[cfg(windows)]
pub(crate) mod watch_job;
#[cfg(windows)]
pub(crate) mod watch_run;

#[cfg(test)]
mod filetime_nanos_tests;
#[cfg(test)]
mod job_cpu_time_tests;
#[cfg(all(test, windows))]
mod not_started_tests;
#[cfg(test)]
mod profile_env_tests;
#[cfg(test)]
mod system_times_busy_tests;
