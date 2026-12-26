use super::Cargo;
use std::io::Write;

impl Drop for Cargo<'_> {
    fn drop(&mut self) {
        let pending = std::mem::take(&mut *self.pending.lock().unwrap_or_else(|e| e.into_inner()));
        for (workspace, target) in pending {
            if !cjin_runner::may_place_cache() {
                return;
            }
            if let Err(error) = self.place_cache(&workspace, &target) {
                let _ = writeln!(std::io::stderr(), "could not place the Cargo build cache of {}: {}",
                    workspace.display(), error.message().replace('\n', "; "));
            }
        }
    }
}
