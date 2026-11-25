use std::process::Command;

/// The command line of the live process `pid`; "" when there is none (or `pid` is not a process id). The cases use it
/// to tell a process their check started from a later process that reused the id.
///
/// On unix it is what `ps -o command=` prints. On Windows it is Win32_Process's CommandLine, read through PowerShell,
/// as Windows has no ps.
pub fn command_line(pid: &str) -> String {
    let out = query(pid).output();
    out.map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string()).unwrap_or_default()
}

#[cfg(not(windows))]
fn query(pid: &str) -> Command {
    let mut cmd = Command::new("ps");
    cmd.args(["-o", "command=", "-p", pid]);
    cmd
}

#[cfg(windows)]
fn query(pid: &str) -> Command {
    let mut cmd = Command::new("powershell");
    let script = format!("(Get-CimInstance Win32_Process -Filter 'ProcessId={pid}').CommandLine");
    cmd.args(["-NoProfile", "-Command", &script]);
    cmd
}
