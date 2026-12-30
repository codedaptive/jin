use cjin_rows::WatchedChanges;
use std::time::SystemTime;

impl super::Changes {
    pub fn since(&self, started: SystemTime) -> WatchedChanges {
        #[cfg(windows)]
        wait_fixed_as_windows_folders_share_no_report_order();
        #[cfg(not(windows))]
        self.close_reports();
        self.seen(started)
    }

    #[cfg(not(windows))]
    fn close_reports(&self) {
        let Some(folder) = self.marks.folder.get() else { return };
        let mark = self.marks.issue(folder);
        let written = std::fs::write(&mark, b"mark");
        let delivered = written.is_ok() && self.marks.wait(&mark, self.mark_deadline);
        let removed = std::fs::remove_file(&mark);
        match written.and(removed) {
            Err(error) => {
                let _ = self.mark_error.set(format!("cannot write or remove a mark in {}: {error}", folder.display()));
            }
            Ok(()) if !delivered => self.late.store(true, std::sync::atomic::Ordering::SeqCst),
            Ok(()) => {}
        }
    }
}

#[cfg(windows)]
fn wait_fixed_as_windows_folders_share_no_report_order() {
    std::thread::sleep(std::time::Duration::from_millis(60));
}
