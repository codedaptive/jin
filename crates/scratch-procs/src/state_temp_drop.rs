use crate::state_temp::StateTemp;

impl Drop for StateTemp {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            if crate::end_owned(&self.path, &self.state_dir()).is_err() {
                self.dir.disable_cleanup(true);
                eprintln!("scratch-procs: kept {}: processes may still run there", self.path.display());
            }
        }
    }
}
