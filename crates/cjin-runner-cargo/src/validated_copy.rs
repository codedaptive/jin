use cjin_execution::Execution;
use std::path::PathBuf;

pub(super) fn validated_copy(ctx: &Execution<'_>, binary: &std::path::Path) -> Result<(PathBuf, std::fs::File), String> {
    let bytes = std::fs::read(binary).map_err(|e| format!("{}: {e}", binary.display()))?;
    let copy = copy_path(ctx.state, binary, &cjin_rows::blob_id(&bytes));
    let publish = || {
        std::fs::create_dir_all(ctx.state.join("bin")).map_err(|e| e.to_string())?;
        let temp = copy.with_extension(format!("{}.partial", std::process::id()));
        std::fs::write(&temp, &bytes).map_err(|e| e.to_string())?;
        set_read_only_executable(&temp)?;
        std::fs::rename(&temp, &copy).map_err(|e| e.to_string())
    };
    if !copy.is_file() {
        publish()?;
    }
    let hold = match cjin_runner::share_copy(&copy) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            publish()?;
            cjin_runner::share_copy(&copy)
        }
        result => result,
    }.map_err(|e| e.to_string())?;
    Ok((copy, hold))
}

pub(super) fn copy_path(state: &std::path::Path, binary: &std::path::Path, hash: &str) -> PathBuf {
    let name = binary.file_name().map_or("test".into(), |n| n.to_string_lossy());
    state.join("bin").join(format!("{name}-{}", &hash[..16]))
}

#[cfg(unix)]
fn set_read_only_executable(path: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o555)).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn set_read_only_executable(_path: &std::path::Path) -> Result<(), String> {
    Ok(())
}
