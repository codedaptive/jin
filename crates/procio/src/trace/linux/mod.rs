//! linux: the learning tracer on Linux, with ptrace. The program starts traced, every process and thread it starts
//! is followed, and the path each recorded syscall names is read at the call.
//!
//! The decoders (registers, syscall tables, wait statuses, path resolution) are pure and build in every test
//! build, so their unit tests run on any host; outside tests they build only where the tracer runs, on x86_64 and
//! aarch64. The rest calls ptrace, waitpid or reads a live process's `/proc`, and builds on Linux on those two
//! architectures alone; `run_traced_linux` builds on every Linux and answers for the others itself.

#[cfg(any(target_arch = "aarch64", test))]
mod aarch64_regs;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod arch;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod get_regs;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod read_tracee_path;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod record_call;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod resolve_traced_path;
#[cfg(target_os = "linux")]
mod run_traced_linux;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod spawn_traced;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod step;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod stop_traced;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod syscall_regs;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod sys;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod traced_call;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod traced_call_of;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod traced_start;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod tracer;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod tracer_start;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod tracer_step;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod wait_event;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod wait_event_of;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod watch_traced;
#[cfg(any(target_arch = "x86_64", test))]
mod x86_64_regs;

#[cfg(target_os = "linux")]
pub(crate) use run_traced_linux::run_traced_linux;

#[cfg(test)]
mod aarch64_regs_tests;
#[cfg(test)]
mod resolve_traced_path_tests;
#[cfg(test)]
mod traced_call_of_tests;
#[cfg(test)]
mod wait_event_of_tests;
#[cfg(test)]
mod x86_64_regs_tests;
