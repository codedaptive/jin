//! windows: the Windows logged and timed runs: the Job Object start and stop, the job's CPU, and the Windows names
//! of home.

#[cfg(windows)]
pub(crate) mod job;
#[cfg(windows)]
mod job_cpu;
pub(crate) mod job_cpu_time;
#[cfg(windows)]
mod job_drop;
#[cfg(windows)]
mod job_start;
#[cfg(windows)]
mod job_terminate;
pub(crate) mod profile_env;
#[cfg(windows)]
pub(crate) mod resume_threads;
#[cfg(windows)]
pub(crate) mod watch_run;

#[cfg(test)]
mod job_cpu_time_tests;
#[cfg(test)]
mod profile_env_tests;
