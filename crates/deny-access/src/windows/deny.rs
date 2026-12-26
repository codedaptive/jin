use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use super::current_sid::current_sid;
use super::put_back::put_back;
use super::run::run;
use super::saved::Saved;
use crate::kind::Kind;

static NEXT_SAVE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn deny(path: &Path, kind: Kind) -> Result<Saved, String> {
    let sid = current_sid()?;
    let acl = std::env::temp_dir().join(format!(
        "deny-access-{}-{}.acl",
        std::process::id(),
        NEXT_SAVE.fetch_add(1, Ordering::Relaxed)
    ));
    let (entry, tree) = match kind {
        Kind::File => (format!("*{sid}:(R)"), None),
        Kind::Folder => (format!("*{sid}:(OI)(CI)(R)"), Some("/T")),
    };
    if let Err(e) = run(Command::new("icacls").arg(path).arg("/save").arg(&acl).args(tree)) {
        let _ = std::fs::remove_file(&acl);
        return Err(e);
    }
    let saved = Saved { acl };
    if let Err(e) = run(Command::new("icacls").arg(path).arg("/deny").arg(entry).args(tree)) {
        return Err(match put_back(path, &saved) {
            Ok(()) => e,
            Err(restore) => format!("{e}; restore after the failed deny also failed: {restore}"),
        });
    }
    Ok(saved)
}
