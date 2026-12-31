use std::path::Path;
use std::process::Command;

use super::current_sid::current_sid;
use super::run::run;
use crate::kind::Kind;

pub(crate) fn apply_deny(path: &Path, kind: Kind) -> Result<(), String> {
    let sid = current_sid()?;
    let entry = match kind {
        Kind::File => format!("*{sid}:(R)"),
        Kind::Folder => format!("*{sid}:(OI)(CI)(R)"),
    };
    run(Command::new("icacls").arg(path).arg("/deny").arg(entry)).map(drop)
}
