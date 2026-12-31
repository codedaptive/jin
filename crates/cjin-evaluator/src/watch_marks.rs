use notify::Watcher;
use std::path::Path;

#[cfg(not(windows))]
impl super::Changes {
    pub fn watch_marks(
        &self,
        watch: &mut impl Watcher,
        own_start: u128,
        sweep: fn(&Path, &str, usize),
    ) -> Result<(), String> {
        let parent = std::env::temp_dir();
        super::sweep_marks(&parent, sweep);
        let folder = make_folder(&parent, own_start).map_err(|error| {
            let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(&parent, &error);
            fault.error(&cause)
        })?;
        watch.watch(&folder.0, notify::RecursiveMode::NonRecursive).map_err(|error| {
            let slower_path = "The same command once the system lets Jin watch that folder, \
                               such as with a raised watch limit";
            cjin_cases::ToolFault::new("cannot-watch", slower_path)
                .error(&format!("cannot watch {}: {error}", folder.0.display()))
        })?;
        let _ = self.marks.folder.set(folder.0.clone());
        let _ = self.mark_folder.set(std::sync::Arc::new(folder));
        Ok(())
    }
}

#[cfg(not(windows))]
fn make_folder(parent: &Path, own_start: u128) -> std::io::Result<super::MarkFolder> {
    use std::os::unix::fs::DirBuilderExt;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let count = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = parent.join(format!("jin-mark-{}-{own_start}-{nanos}-{count}", std::process::id()));
    std::fs::DirBuilder::new().mode(0o700).create(&path)?;
    let mut folder = super::MarkFolder(path);
    folder.0 = folder.0.canonicalize()?;
    Ok(folder)
}

#[cfg(windows)]
impl super::Changes {
    pub fn watch_marks(
        &self,
        _watch: &mut impl Watcher,
        _own_start: u128,
        _sweep: fn(&Path, &str, usize),
    ) -> Result<(), String> {
        Ok(())
    }
}
