use std::path::{Path, PathBuf};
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
    let tree = match kind {
        Kind::File => None,
        Kind::Folder => Some("/T"),
    };
    if let Err(e) = run(Command::new("icacls").arg(path).arg("/save").arg(&acl).args(tree)) {
        let _ = std::fs::remove_file(&acl);
        return Err(e);
    }
    let saved = Saved { acl };
    let denied = match kind {
        Kind::File => add_deny(path, &format!("*{sid}:(R)")),
        Kind::Folder => deny_tree(path, &sid),
    };
    if let Err(e) = denied {
        return Err(match put_back(path, &saved) {
            Ok(()) => e,
            Err(restore) => format!("{e}; restore after the failed deny also failed: {restore}"),
        });
    }
    Ok(saved)
}

fn deny_tree(folder: &Path, sid: &str) -> Result<(), String> {
    let mut targets = Vec::new();
    list_contents_first(folder, &mut targets)?;
    for (target, rights) in &targets {
        add_deny(target, &format!("*{sid}:{rights}"))?;
    }
    Ok(())
}

fn list_contents_first(folder: &Path, targets: &mut Vec<(PathBuf, &'static str)>) -> Result<(), String> {
    for child in std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))? {
        let child = child.map_err(|e| format!("{}: {e}", folder.display()))?;
        let path = child.path();
        let kind = child.file_type().map_err(|e| format!("{}: {e}", path.display()))?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            list_contents_first(&path, targets)?;
        } else {
            targets.push((path, "(R)"));
        }
    }
    targets.push((folder.to_path_buf(), "(OI)(CI)(R)"));
    Ok(())
}

fn add_deny(target: &Path, entry: &str) -> Result<(), String> {
    run(Command::new("icacls").arg(target).arg("/deny").arg(entry)).map(drop)
}
