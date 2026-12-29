use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::trace::linux::change::Change;
use crate::trace::linux::read_lost::read_lost;
use crate::trace::linux::read_tracee_path::read_tracee_path;
use crate::trace::linux::recorded::Recorded;
use crate::trace::linux::resolve_traced_path::resolve_traced_path;
use crate::trace::linux::traced_call::TracedCall;
use crate::unseen_why::UnseenWhy;

pub(crate) fn record_call(pid: i32, call: TracedCall) -> Result<Option<Recorded>, UnseenWhy> {
    let link = |name: String| seen(fs::read_link(format!("/proc/{pid}/{name}")).map(Some));
    let named = |dirfd: Option<i32>, addr: u64| -> Result<Option<(PathBuf, bool)>, UnseenWhy> {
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
        resolve_traced_path(&path, base.as_deref(), dirfd.is_some()).map_err(|_| UnseenWhy::ReadLost)
    };
    let read = |(path, unresolved)| Recorded::Read(path, unresolved);
    Ok(match call {
        TracedCall::Path { dirfd, addr } => named(dirfd, addr)?.map(read),
        TracedCall::Listing { fd } => {
            resolve_traced_path(Path::new(""), link(format!("fd/{fd}"))?.as_deref(), true)
                .map_err(|_| UnseenWhy::ReadLost)?
                .map(read)
        }
        TracedCall::Remove { dirfd, addr } => {
            named(dirfd, addr)?.map(|(path, unresolved)| Recorded::Change(Change::Remove { path, unresolved }))
        }
        TracedCall::Rename { from_dirfd, from_addr, to_dirfd, to_addr, effect } => named(from_dirfd, from_addr)?
            .zip(named(to_dirfd, to_addr)?)
            .map(|((from, unresolved_from), (to, unresolved_to))| {
                Recorded::Change(Change::Rename { from, to, unresolved_from, unresolved_to, effect })
            }),
    })
}

fn seen<T>(read: io::Result<Option<T>>) -> Result<Option<T>, UnseenWhy> {
    match read {
        Ok(value) => Ok(value),
        Err(error) if read_lost(&error) => Err(UnseenWhy::ReadLost),
        Err(_) => Ok(None),
    }
}
