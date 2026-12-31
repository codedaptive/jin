//! linux: the learning tracer on Linux, with ptrace. The program starts traced, every process and thread it starts
//! is followed, and the path each recorded syscall names is read at the call.
//!
//! The decoders (registers, 32-bit call checks, syscall tables, wait statuses, path resolution, lost reads, the
//! kill-wait line) are pure and build in every test build, so their unit tests run on any host; outside tests they
//! build only where the tracer runs, on x86_64 and aarch64. The rest calls ptrace, waitpid or reads a live process's `/proc`, and builds on Linux on those
//! two architectures alone; `run_traced_linux` builds on every Linux and answers for the others itself.
//!
//! Each syscall entry is checked for a 32-bit call before it is decoded: by the arch `PTRACE_GET_SYSCALL_INFO`
//! reports where the kernel has it (Linux 5.3 and later), else by cs 0x23 (word 17 of `user_regs_struct`) on x86_64
//! and by the 72-byte compat register set on aarch64. Such a program is named unseen as `Compat32`, and one whose
//! call could not be read while it was alive as `ReadLost`, each program once. The limit: before 5.3, an `int 0x80`
//! call from 64-bit code keeps cs 0x33 and is decoded with the 64-bit table, not seen as 32-bit.

#[cfg(any(target_arch = "aarch64", test))]
mod aarch64_compat32;
#[cfg(any(target_arch = "aarch64", test))]
mod aarch64_regs;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod arch;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod change;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod get_regs;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod hand_off;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod hand_off_unread;
#[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), test))]
mod hand_off_wait;
#[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), test))]
mod kill_wait_line;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod read_kind_of;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod accesses;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "x86_64")))]
mod process;
#[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), test))]
mod read_lost;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod read_tracee_path;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod record_call;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod recorded;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod resolve_traced_path;
#[cfg(target_os = "linux")]
mod run_traced_linux;
#[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), test))]
mod shown;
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
#[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), test))]
mod traced_by;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod traced_call;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", test))]
mod traced_call_of;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod traced_start;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod tracee_unseen;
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
mod x86_64_compat32;
#[cfg(any(target_arch = "x86_64", test))]
mod x86_64_regs;

#[cfg(target_os = "linux")]
pub(crate) use run_traced_linux::run_traced_linux;

#[cfg(test)]
mod aarch64_compat32_tests;
#[cfg(test)]
mod aarch64_regs_tests;
#[cfg(all(test, target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod hand_off_unread_tests;
#[cfg(test)]
mod hand_off_wait_tests;
#[cfg(test)]
mod kill_wait_line_tests;
#[cfg(test)]
mod read_lost_tests;
#[cfg(test)]
mod resolve_traced_path_tests;
#[cfg(all(test, target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod spawn_traced_tests;
#[cfg(test)]
mod traced_by_tests;
#[cfg(test)]
mod traced_call_of_tests;
#[cfg(test)]
mod wait_event_of_tests;
#[cfg(all(test, target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod watch_traced_tests;
#[cfg(test)]
mod x86_64_compat32_tests;
#[cfg(test)]
mod x86_64_regs_tests;
