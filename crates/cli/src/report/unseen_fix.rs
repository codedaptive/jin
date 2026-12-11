//! unseen_fix: what to do about a program a learning run could not watch (spec s8, "A learning run").
use procio::{Unseen, UnseenWhy, PROTECTED_FOLDERS};
use std::sync::LazyLock;

/// The fix for a program under the protected folders, naming each of procio's `PROTECTED_FOLDERS` in order, as spec
/// s8 writes it: `start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on
/// Linux`.
static OUTSIDE_PROTECTED: LazyLock<String> = LazyLock::new(|| {
    let (last, rest) = PROTECTED_FOLDERS.split_last().expect("procio names at least one protected folder");
    format!("start the tool by a path outside {} and {last}, or make the learning run on Linux", rest.join(", "))
});

/// The action for `unseen`, by why it was not watched. A protected program under one of the system's protected
/// folders (procio's `under_protected_folder`, compared by path component) can be started by another path, unless
/// `rebuilt`: the check's second learning run compiled again, so the build makes the program anew and no other path
/// avoids it. A protected program elsewhere (a hardened binary), or a rebuilt one, leaves only Linux. `rebuilt` does
/// not change the action for any other reason.
pub fn unseen_fix(unseen: &Unseen, rebuilt: bool) -> &'static str {
    match unseen.why {
        UnseenWhy::Protected if !rebuilt && procio::under_protected_folder(&unseen.program) => {
            OUTSIDE_PROTECTED.as_str()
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
