use crate::held::Held;
use std::process::Command;

impl Held {
    pub(crate) fn spawn(command: &mut Command) -> std::io::Result<Held> {
        let child = cjin_runner::own_group(command).spawn()?;
        let mut held = Held { child, family: cjin_runner::Family::default() };
        held.family.hold(&held.child);
        Ok(held)
    }
}
