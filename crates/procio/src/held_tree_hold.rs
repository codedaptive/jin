use std::io;
use std::process::Child;

use crate::HeldTree;

impl HeldTree {
    pub fn hold(child: &Child) -> io::Result<HeldTree> {
        #[cfg(windows)]
        {
            let job = crate::windows::job::Job::assign(child)?;
            if let Err(error) = job.release() {
                std::mem::forget(job);
                return Err(error);
            }
            Ok(HeldTree { job: Some(job) })
        }
        #[cfg(not(windows))]
        {
            let _ = child;
            Ok(HeldTree::default())
        }
    }
}
