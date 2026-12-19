use std::process::{Child, Command};

pub fn held_spawn(command: &mut Command) -> std::io::Result<(Child, crate::Family)> {
    crate::own_group(command);
    let (child, held) = procio::HeldTree::spawn(command)?;
    Ok((child, crate::Family { seen: Default::default(), held }))
}
