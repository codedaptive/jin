use std::path::Path;

pub(super) fn lock_absent(read_only: bool, tracked: bool, error: &str) -> Option<String> {
    not_yet_known(read_only, tracked, error, Path::exists)
}

fn not_yet_known(read_only: bool, tracked: bool, error: &str, exists: impl FnOnce(&Path) -> bool) -> Option<String> {
    if !read_only || tracked {
        return None;
    }
    let lock = error.lines().find_map(|line| {
        [
            ("error: cannot update the lock file ", " because --locked was passed to prevent this"),
            ("error: cannot create the lock file ", " because --locked was passed to prevent this"),
            ("error: the lock file ", " needs to be updated but --locked was passed to prevent this"),
        ].into_iter().find_map(|(start, end)| Some(line.split_once(start)?.1.split_once(end)?.0))
    })?;
    Some(if exists(Path::new(lock)) {
        format!("{lock}: Cargo.lock needs updating, and a call that writes nothing never lets Cargo write it, so this root's tests are not yet known. Next: cjin prove.")
    } else {
        format!("{lock}: no Cargo.lock, and a call that writes nothing never lets Cargo write one, so this root's tests are not yet known. Next: cjin prove.")
    })
}

#[cfg(test)]
#[path = "lock_absent_tests.rs"]
mod tests;
