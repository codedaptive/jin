use std::io::Write;

use crate::deny::Deny;
use crate::platform;

impl Drop for Deny {
    fn drop(&mut self) {
        if let Some(saved) = self.saved.take() {
            if let Err(detail) = platform::put_back(&self.path, &saved) {
                let _ = writeln!(
                    std::io::stderr(),
                    "deny-access: could not restore {}: {detail}",
                    self.path.display()
                );
            }
        }
    }
}
