pub const ACCEPTED_UNSEEN: &[&str] = &[
    "true", "false", "echo", "printf", "sleep", "ps", "pgrep", "kill", "uname", "date", "hostname", "id", "whoami",
    "vm_stat", "sysctl", "sw_vers", "getconf", "launchctl", "lsof",
];

pub fn accepted_unseen(entry: &procio::Unseen) -> Option<&std::path::Path> {
    if entry.why != procio::UnseenWhy::Protected {
        return None;
    }
    let name = entry.program.file_name()?.to_str()?;
    ACCEPTED_UNSEEN.contains(&name).then_some(&entry.program)
}
