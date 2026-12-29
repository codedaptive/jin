use crate::accepted_unseen::accepted_unseen;
use crate::env_var::env_var;
use crate::in_place::in_place;
use crate::keeps_out::keeps_out;
use crate::started_by_test::started_by_test;
use crate::system_program::system_program;
use crate::signature::{signature, Signature};
use crate::under_protected_folder::under_protected_folder;
use crate::signed_copy::signed_copy;
use crate::substitute::Substitute;
use crate::tool_image::HARDENED;
use std::ffi::{CString, OsStr};
use std::fs::{self, File};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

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
    if accepted_unseen(config, &original) {
        return if alias { redirect(&original, None, false) } else { None };
    }
    let Some((file, cause)) = candidate(&original) else {
        return if alias { redirect(&original, None, false) } else { None };
    };
    if cause.is_some() || started_by_test() {
        let cause = cause.unwrap_or("a program a test starts runs as itself");
        return redirect(&original, Some(format!("cannot prepare traced copy: {cause}")), true);
    }
    let link = alias || on_path(tools, name).as_deref() == Some(&original);
    match signed_copy(tools, name, file, link) {
        Ok(copy) => redirect(&copy, None, false),
        Err(error) => redirect(&original, Some(format!("cannot prepare traced copy: {error}")), false),
    }
}

fn candidate(path: &Path) -> Option<(File, Option<&'static str>)> {
    let file = File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.permissions().mode() & 0o111 == 0 {
        return None;
    }
    let bytes = crate::path_base::descriptor_path(file.as_raw_fd())?;
    let real = Path::new(OsStr::from_bytes(&bytes));
    let system = system_program(real);
    if in_place(path, real) {
        return None;
    }
    if !system && (under_protected_folder(path) || under_protected_folder(real)) {
        return None;
    }
    if !keeps_out(real, &file) {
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
    std::env::split_paths(&env_var(c"PATH")?)
        .filter(|dir| dir != tools)
        .map(|dir| dir.join(name))
        .find(|p| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}
