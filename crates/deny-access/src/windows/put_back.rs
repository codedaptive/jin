use std::fs;
use std::path::Path;
use std::process::Command;

use super::run::run;
use super::saved::Saved;

pub(crate) fn put_back(path: &Path, saved: &Saved) -> Result<(), String> {
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    match run(Command::new("icacls").arg(folder).arg("/restore").arg(&saved.acl)) {
        Ok(_) => {
            let _ = fs::remove_file(&saved.acl);
            Ok(())
        }
        Err(e) => Err(format!("{e}; the saved ACL is kept at {}", saved.acl.display())),
    }
}
