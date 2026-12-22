use std::io;
use std::process::{Child, Command};

use crate::HeldTree;

impl HeldTree {
    pub fn spawn(command: &mut Command) -> io::Result<(Child, HeldTree)> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;

            command.creation_flags(CREATE_SUSPENDED);
            let spawned = command.spawn();
            command.creation_flags(0);
            let mut child = spawned?;
            let started = crate::windows::job::Job::assign(&child).and_then(|job| {
                job.release()?;
                crate::windows::resume_threads::resume_threads(child.id())?;
                Ok(job)
            });
            match started {
                Ok(job) => Ok((child, HeldTree { job: Some(job) })),
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    Err(error)
                }
            }
        }
        #[cfg(not(windows))]
        {
            Ok((command.spawn()?, HeldTree::default()))
        }
    }
}
