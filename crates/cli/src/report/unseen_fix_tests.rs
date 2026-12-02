use super::unseen_fix::unseen_fix;
use procio::{Unseen, UnseenWhy};

#[test]
fn unseen_fix_names_the_action_for_each_reason() {
    let rows = [
        ("protected bin", "/bin/sh", UnseenWhy::Protected, "start the tool by a path outside those folders or make the learning run on Linux"),
        ("protected usr", "/usr/bin/swift", UnseenWhy::Protected, "start the tool by a path outside those folders or make the learning run on Linux"),
        ("protected elsewhere", "/Users/x/tool", UnseenWhy::Protected, "make the learning run on Linux"),
        ("component boundary", "/binary/x", UnseenWhy::Protected, "make the learning run on Linux"),
        ("ptrace", "/tool", UnseenWhy::TraceForbidden, "this machine forbids ptrace (a container's or the kernel's security setting): make the learning run where ptrace is allowed"),
        ("injection", "/tool", UnseenWhy::NotInjected, "Jin's tracer could not be loaded into it (a program built for another processor, such as a 32-bit one): run a build of it for this machine's processor, or make the learning run on Linux"),
        ("start", "/tool", UnseenWhy::TracerCannotStart, "Jin's tracer could not start on this machine: make the learning run on another machine"),
        ("32 bit", "/tool", UnseenWhy::Compat32, "a 32-bit program's calls cannot be read: run a 64-bit build of it, or name what it reads in also"),
        ("lost", "/tool", UnseenWhy::ReadLost, "run ccjin learn again; if it repeats, name what the program reads in also"),
    ];
    for (name, program, why, expected) in rows {
        assert_eq!(unseen_fix(&Unseen { program: program.into(), why }), expected, "{name}");
    }
}
