use super::Cargo;
use cjin_runner::{sweep_dead, RunFolder};
use std::path::{Path, PathBuf};

pub(super) fn validated_copy(runner: &Cargo, binary: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(binary).map_err(|e| format!("{}: {e}", binary.display()))?;
    let folder = runner.staging.get_or_init(|| {
        let parent = runner.ctx.state.join("staged");
        sweep_dead(&parent, "");
        RunFolder::make(&parent, "").map_err(|e| e.to_string())
    }).as_ref().map_err(Clone::clone)?;
    let copy = copy_path(folder.path(), binary, &cjin_rows::blob_id(&bytes));
    if !copy.is_file() {
        let temp = copy.with_extension(format!("{}.partial", std::process::id()));
        std::fs::write(&temp, &bytes).map_err(|e| e.to_string())?;
        set_read_only_executable(&temp)?;
        std::fs::rename(&temp, &copy).map_err(|e| e.to_string())?;
    }
    Ok(copy)
}

fn copy_path(folder: &Path, binary: &Path, hash: &str) -> PathBuf {
    let name = binary.file_name().map_or("test".into(), |n| n.to_string_lossy());
    folder.join(format!("{name}-{}", &hash[..16]))
}

#[cfg(test)]
#[path = "validated_copy_tests.rs"]
mod tests;

#[cfg(unix)]
fn set_read_only_executable(path: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o555)).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn set_read_only_executable(path: &std::path::Path) -> Result<(), String> {
    let mut permissions = std::fs::metadata(path).map_err(|e| e.to_string())?.permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).map_err(|e| e.to_string())
}
