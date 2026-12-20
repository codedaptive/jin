use cjin_cases::ToolFault;

pub(super) fn lock_stale(error: String) -> String {
    for line in error.lines() {
        for (start, end) in [
            ("error: cannot update the lock file ", " because --locked was passed to prevent this"),
            ("error: cannot create the lock file ", " because --locked was passed to prevent this"),
            ("error: the lock file ", " needs to be updated but --locked was passed to prevent this"),
        ] {
            let Some((_, rest)) = line.split_once(start) else { continue };
            let Some((lock, _)) = rest.split_once(end) else { continue };
            let dir = lock.rsplit_once(['/', '\\']).map_or(".", |(dir, _)| dir);
            let cause = format!("cargo could not use {lock} as it is under --locked; git tracks it, so Jin left it unchanged.");
            return ToolFault::new("lock-stale", slower_path(dir)).error(&cause);
        }
    }
    error
}

fn slower_path(dir: &str) -> String {
    format!("cargo update --workspace --manifest-path {dir}/Cargo.toml, then commit {dir}/Cargo.lock, then the same command")
}

#[cfg(test)]
#[path = "lock_stale_tests.rs"]
mod tests;
