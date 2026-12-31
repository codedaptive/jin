use std::io::Write;

use crate::deny::Deny;
use crate::platform;

impl Drop for Deny {
    fn drop(&mut self) {
        if let Some(saved) = self.saved.take() {
            if let Err(detail) = platform::put_back(&self.path, &saved) {
                let line = format!("deny-access: could not restore {}: {detail}", self.path.display());
                if std::thread::panicking() {
                    let _ = writeln!(std::io::stderr(), "{line}");
                } else {
                    panic!("{line}");
                }
            }
        }
    }
}
