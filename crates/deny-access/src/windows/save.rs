use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use super::run::run;
use super::saved::Saved;

static NEXT_SAVE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn save(path: &Path) -> Result<Saved, String> {
    let acl = std::env::temp_dir().join(format!(
        "deny-access-{}-{}.acl",
        std::process::id(),
        NEXT_SAVE.fetch_add(1, Ordering::Relaxed)
    ));
    if let Err(e) = run(Command::new("icacls").arg(path).arg("/save").arg(&acl)) {
        let _ = std::fs::remove_file(&acl);
        return Err(e);
    }
    Ok(Saved { acl })
}
