use std::fs;

use super::run_token::RunToken;

impl Drop for RunToken {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        for folder in &self.made {
            let _ = fs::remove_dir(folder);
        }
    }
}
