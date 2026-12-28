use crate::{Ending, RunError};

impl RunError {
    pub fn gone(id: &str) -> Self {
        Self::from(Ending::Gone {
            message: format!("dropped {id}: the run of its file collected no test by that id, so it is gone and nothing is stored for it"),
        })
    }
}

#[cfg(test)]
#[path = "gone_tests.rs"]
mod tests;
