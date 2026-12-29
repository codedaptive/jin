use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::trace::linux::read_lost::read_lost;
use crate::trace::linux::read_tracee_path::read_tracee_path;
use crate::trace::linux::resolve_traced_path::resolve_traced_path;
use crate::trace::linux::traced_call::TracedCall;
use crate::unseen_why::UnseenWhy;

pub(crate) fn record_call(pid: i32, call: TracedCall) -> Result<Option<(PathBuf, bool)>, UnseenWhy> {
    let link = |name: String| seen(fs::read_link(format!("/proc/{pid}/{name}")).map(Some));
    match call {
        TracedCall::Path { dirfd, addr } => {
            let Some(path) = seen(read_tracee_path(pid, addr))? else {
                return Ok(None);
            };
            let base = match dirfd {
                _ if path.has_root() => None,
                None => link("cwd".to_owned())?,
                Some(fd) => link(format!("fd/{fd}"))?,
            };
            if base.is_none() && path.is_relative() && !path.as_os_str().is_empty() {
                return Err(UnseenWhy::UnknownBase);
            }
            resolve_traced_path(&path, base.as_deref(), dirfd.is_some())
        }
        TracedCall::Listing { fd } => resolve_traced_path(Path::new(""), link(format!("fd/{fd}"))?.as_deref(), true),
    }.map_err(|_| UnseenWhy::ReadLost)
}

fn seen<T>(read: io::Result<Option<T>>) -> Result<Option<T>, UnseenWhy> {
    match read {
        Ok(value) => Ok(value),
        Err(error) if read_lost(&error) => Err(UnseenWhy::ReadLost),
        Err(_) => Ok(None),
    }
}
