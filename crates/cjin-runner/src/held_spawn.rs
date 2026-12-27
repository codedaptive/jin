use std::process::{Child, Command};

pub fn held_spawn(command: &mut Command) -> std::io::Result<(Child, crate::Family)> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    procio::seal_fds(command, true);
    let (child, held) = procio::HeldTree::spawn(command)?;
    let pid = child.id();
    let root = procio::process_start_at(pid).map(|started| (pid, started));
    #[cfg(not(windows))]
    let _ = held;
    Ok((child, crate::Family {
        root,
        seen: Default::default(),
        #[cfg(windows)]
        held,
    }))
}
