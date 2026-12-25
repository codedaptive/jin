use tempfile::TempDir;

use crate::state_temp::StateTemp;

impl StateTemp {
    pub fn new(dir: TempDir) -> StateTemp {
        let path = std::fs::canonicalize(dir.path())
            .unwrap_or_else(|e| panic!("scratch-procs: cannot resolve {}: {e}", dir.path().display()));
        let state = StateTemp { dir, path };
        let ting = state.state_dir();
        std::fs::create_dir_all(&ting)
            .unwrap_or_else(|e| panic!("scratch-procs: cannot create {}: {e}", ting.display()));
        state
    }
}
