use crate::CliTing;

impl Drop for CliTing {
    fn drop(&mut self) {
        if cjin_runner::stop_requested() {
            let watchers = self.watchers.get_mut().unwrap_or_else(|e| e.into_inner());
            for handle in watchers.drain(..) {
                let _ = handle.join();
            }
        }
    }
}
