use std::path::Path;

use super::run_token::RunToken;

impl RunToken {
    pub fn path(&self) -> &Path {
        &self.path
    }
}
