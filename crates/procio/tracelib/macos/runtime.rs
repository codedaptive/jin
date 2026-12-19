//! Resolve a tools link back through the test's PATH on every launch. A stale
//! link must never select yesterday's bytes or shadow a different installation.
use crate::signature::{signature, Signature};
use crate::under_protected_folder::under_protected_folder;
use crate::signed_copy::signed_copy;
use crate::substitute::{copy_of, Substitute};
use crate::tool_image::HARDENED;
use std::ffi::{CString, OsStr};
use std::fs::{self, File};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const SYSTEM: [&str; 4] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"];

/// Resolve old tools links first. Test the installed name before selecting any copy.
pub(super) fn runtime(config: &crate::config::Config, asked: &[u8]) -> Option<Substitute> {
    let tools = config.tools.as_deref()?;
    let asked = Path::new(OsStr::from_bytes(asked));
    let name = asked.file_name()?;
    let alias = asked.parent() == Some(tools) && is_link(tools, asked);
    let original = if alias {
        on_path(tools, name).unwrap_or_else(|| tools.join(HARDENED).join("missing").join(name))
    } else {
        asked.to_owned()
    };
    let redirect = |path: &Path, failure, untraced| {
        Some(Substitute {
            path: CString::new(path.as_os_str().as_bytes()).ok()?,
            original: Some(CString::new(original.as_os_str().as_bytes()).ok()?),
            failure,
            untraced,
            argv: None,
        })
    };
    if original.parent().is_some_and(|dir| SYSTEM.iter().any(|root| dir == Path::new(root)))
        && config.unseen.as_ref().is_some_and(|names| std::env::split_paths(names).any(|n| n.as_os_str() == name))
    {
        return if alias { redirect(&original, None, false) } else { None };
    }
    if under_protected_folder(asked) {
        if let Some(path) = copy_of(tools, asked.as_os_str().as_bytes()) {
            return Some(Substitute { original: None, failure: None, untraced: false, path, argv: None });
        }
    }
    let Some((file, cause)) = candidate(&original) else {
        return if alias { redirect(&original, None, false) } else { None };
    };
    if let Some(cause) = cause {
        return redirect(&original, Some(format!("cannot prepare traced copy: {cause}")), true);
    }
    let link = alias || on_path(tools, name).as_deref() == Some(&original);
    match signed_copy(tools, name, file, link) {
        Ok(copy) => redirect(&copy, None, false),
        Err(error) => redirect(&original, Some(format!("cannot prepare traced copy: {error}")), false),
    }
}

/// System programs reached through a symlink are still system programs.
fn candidate(path: &Path) -> Option<(File, Option<&'static str>)> {
    let file = File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.permissions().mode() & 0o111 == 0 {
        return None;
    }
    let bytes = crate::path_base::descriptor_path(file.as_raw_fd())?;
    let real = Path::new(OsStr::from_bytes(&bytes));
    let system = real == Path::new("/usr/libexec/path_helper") || SYSTEM.iter().any(|dir| real.starts_with(dir));
    // A runner may require the installed linker or signer. The ordinary
    // protected launch record still goes to every layer for its own checks.
    if system && under_protected_folder(path) && std::env::var_os("JIN_SYSTEM_TOOLS")
        .is_some_and(|names| std::env::split_paths(&names).any(|n| Some(n.as_os_str()) == path.file_name()))
    {
        return None;
    }
    if !system && (under_protected_folder(path) || under_protected_folder(real)) {
        return None;
    }
    match signature(&file, system)? {
        Signature::Hardened(cause) => Some((file, cause)),
        Signature::Plain if system => Some((file, None)),
        _ => None,
    }
}

pub(super) fn is_link(tools: &Path, path: &Path) -> bool {
    fs::read_link(path).is_ok_and(|target| target.starts_with(tools.join(HARDENED)))
}

fn on_path(tools: &Path, name: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|dir| dir != tools)
        .map(|dir| dir.join(name))
        .find(|p| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}
