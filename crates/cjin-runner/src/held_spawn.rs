use std::process::{Child, Command};

pub fn held_spawn(command: &mut Command) -> std::io::Result<(Child, crate::Family)> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    procio::seal_fds(command, true);
    let (child, held) = procio::HeldTree::spawn(command)?;
    #[cfg(not(windows))]
    let _ = held;
    Ok((child, crate::Family {
        seen: Default::default(),
        #[cfg(windows)]
        held,
    }))
}
