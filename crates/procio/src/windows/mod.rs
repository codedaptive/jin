//! windows: the Windows logged, timed and traced runs: the Job Object start and stop, the job's CPU, the port that
//! names each process joining a traced run's job and its program, and the Windows names of home.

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
pub(crate) mod process_image;
pub(crate) mod profile_env;
#[cfg(windows)]
pub(crate) mod resume_threads;
#[cfg(windows)]
pub(crate) mod watch_job;
#[cfg(windows)]
pub(crate) mod watch_run;

#[cfg(test)]
mod job_cpu_time_tests;
#[cfg(test)]
mod profile_env_tests;
