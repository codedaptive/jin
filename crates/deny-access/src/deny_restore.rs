use crate::deny::Deny;
use crate::platform;
use crate::restore_error::RestoreError;

impl Deny {
    pub fn restore(mut self) -> Result<(), RestoreError> {
        match self.saved.take() {
            Some(saved) => platform::put_back(&self.path, &saved).map_err(|detail| RestoreError {
                path: self.path.clone(),
                detail,
            }),
            None => Ok(()),
        }
    }
}
