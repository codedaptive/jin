use cjin_execution::Context;
use std::path::PathBuf;
/// The validated binary copied into Jin's private folder under its own hash, read-only, so a build that replaces
/// the original during the run cannot change what runs.
pub(super) fn validated_copy(ctx: &Context, binary: &std::path::Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(binary).map_err(|e| format!("{}: {e}", binary.display()))?;
    let name = format!(
        "{}-{}",
        binary.file_name().map_or("test".into(), |n| n.to_string_lossy().into_owned()),
        &cjin_execution::blob_id(&bytes)[..16]
    );
    let copy = ctx.bin_dir().join(name);
    if !copy.is_file() {
        std::fs::create_dir_all(ctx.bin_dir()).map_err(|e| e.to_string())?;
        let temp = copy.with_extension("partial");
        std::fs::write(&temp, &bytes).map_err(|e| e.to_string())?;
        set_read_only_executable(&temp)?;
        std::fs::rename(&temp, &copy).map_err(|e| e.to_string())?;
    }
    Ok(copy)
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

/// What cargo needs under a scratch home: the real toolchain and cargo homes.
pub(super) fn toolchain_env() -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let get = |var: &str, default: &str| std::env::var(var).unwrap_or_else(|_| format!("{home}/{default}"));
    vec![("CARGO_HOME".into(), get("CARGO_HOME", ".cargo")), ("RUSTUP_HOME".into(), get("RUSTUP_HOME", ".rustup"))]
}
