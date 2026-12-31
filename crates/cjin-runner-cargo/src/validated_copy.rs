use super::{run_bin::run_bin, Cargo};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::fs;

pub(super) fn validated_copy(runner: &Cargo<'_>, binary: &Path) -> Result<PathBuf, String> {
    let mut slot = runner.run_bin.lock().unwrap_or_else(|e| e.into_inner());
    let (dir, _) = match slot.as_ref() {
        Some(run) => run,
        None => slot.insert(run_bin(runner.ctx.state).map_err(|e| e.to_string())?),
    };
    stage(dir, binary).map_err(|e| format!("{}: {e}", binary.display()))
}

fn stage(dir: &Path, binary: &Path) -> io::Result<PathBuf> {
    let name = binary.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let mut copy = dir.join(name);
    let mut source = fs::File::open(binary)?;
    let mut file = match fs::File::create_new(&copy) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let subdir = dir.join(format!("copy-{}", fs::read_dir(dir)?.count()));
            fs::create_dir(&subdir)?;
            copy = subdir.join(name);
            fs::File::create_new(&copy)?
        }
        result => result?,
    };
    io::copy(&mut source, &mut file)?;
    file.flush()?;
    let mut permissions = file.metadata()?.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(0o555);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(true);
    file.set_permissions(permissions)?;
    Ok(copy)
}

pub(super) fn toolchain_env() -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let get = |var: &str, default: &str| std::env::var(var).unwrap_or_else(|_| format!("{home}/{default}"));
    vec![("CARGO_HOME".into(), get("CARGO_HOME", ".cargo")), ("RUSTUP_HOME".into(), get("RUSTUP_HOME", ".rustup"))]
}
