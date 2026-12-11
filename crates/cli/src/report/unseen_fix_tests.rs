use super::unseen_fix::unseen_fix;
use procio::{Unseen, UnseenWhy};

#[test]
fn unseen_fix_names_the_action_for_each_reason() {
    let folders = "start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux";
    let rows = [
        ("protected bin", "/bin/sh", UnseenWhy::Protected, false, folders),
        ("protected usr", "/usr/bin/swift", UnseenWhy::Protected, false, folders),
        ("protected elsewhere", "/Users/x/tool", UnseenWhy::Protected, false, "make the learning run on Linux"),
        ("component boundary", "/binary/x", UnseenWhy::Protected, false, "make the learning run on Linux"),
        ("protected rebuilt", "/usr/bin/cc", UnseenWhy::Protected, true, "make the learning run on Linux"),
        ("protected elsewhere rebuilt", "/Users/x/tool", UnseenWhy::Protected, true, "make the learning run on Linux"),
        ("ptrace", "/tool", UnseenWhy::TraceForbidden, false, "this machine forbids ptrace (a container's or the kernel's security setting): make the learning run where ptrace is allowed"),
        ("ptrace rebuilt", "/tool", UnseenWhy::TraceForbidden, true, "this machine forbids ptrace (a container's or the kernel's security setting): make the learning run where ptrace is allowed"),
        ("injection", "/tool", UnseenWhy::NotInjected, false, "Jin's tracer could not be loaded into it (a program built for another processor, such as a 32-bit one): run a build of it for this machine's processor, or make the learning run on Linux"),
        ("start", "/tool", UnseenWhy::TracerCannotStart, false, "Jin's tracer could not start on this machine: make the learning run on another machine"),
        ("32 bit", "/tool", UnseenWhy::Compat32, false, "a 32-bit program's calls cannot be read: run a 64-bit build of it, or name what it reads in also"),
        ("lost", "/tool", UnseenWhy::ReadLost, false, "run ccjin learn again; if it repeats, name what the program reads in also"),
        ("lost rebuilt", "/bin/sh", UnseenWhy::ReadLost, true, "run ccjin learn again; if it repeats, name what the program reads in also"),
    ];
    for (name, program, why, rebuilt, expected) in rows {
        assert_eq!(unseen_fix(&Unseen { program: program.into(), why }, rebuilt), expected, "{name}");
    }
}
