//! unseen_fix: what to do about a program a learning run could not watch (spec s8, "A learning run").
use procio::{Unseen, UnseenWhy};
use std::path::Path;

/// The folders macOS protects: a program under one of them drops the tracer for itself and all it starts.
const PROTECTED: [&str; 4] = ["/usr/bin", "/bin", "/sbin", "/System"];

/// The action for `unseen`, by why it was not watched. A protected program under one of the system's folders can be
/// started by another path; one protected elsewhere (a hardened binary) cannot. The folder test is by path
/// components, so `/binary/x` is not under `/bin`.
pub fn unseen_fix(unseen: &Unseen) -> &'static str {
    match unseen.why {
        UnseenWhy::Protected if PROTECTED.iter().any(|f| unseen.program.starts_with(Path::new(f))) => {
            "start the tool by a path outside those folders or make the learning run on Linux"
        }
        UnseenWhy::Protected => "make the learning run on Linux",
        UnseenWhy::TraceForbidden => {
            "this machine forbids ptrace (a container's or the kernel's security setting): make the learning run \
             where ptrace is allowed"
        }
        UnseenWhy::NotInjected => {
            "Jin's tracer could not be loaded into it (a program built for another processor, such as a 32-bit one): \
             run a build of it for this machine's processor, or make the learning run on Linux"
        }
        UnseenWhy::TracerCannotStart => {
            "Jin's tracer could not start on this machine: make the learning run on another machine"
        }
        UnseenWhy::Compat32 => {
            "a 32-bit program's calls cannot be read: run a 64-bit build of it, or name what it reads in also"
        }
        UnseenWhy::ReadLost => "run ccjin learn again; if it repeats, name what the program reads in also",
    }
}
