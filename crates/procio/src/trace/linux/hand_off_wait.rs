use std::io;
use std::time::Duration;

use super::shown::Shown;
use crate::wait_deadline::wait_deadline;

pub(super) fn hand_off_wait(
    traced: Option<bool>,
    timeout: Duration,
    mut wait: impl FnMut(bool) -> io::Result<Shown>,
    detach: impl FnOnce(),
) {
    match traced {
        Some(false) => return,
        Some(true) => loop {
            match wait(true) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Ok(Shown::Ended) => return,
                _ => break,
            }
        },
        None => {
            let poll = || match wait(false) {
                Ok(Shown::Nothing) => Ok(None),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
                answer => Ok(Some(answer)),
            };
            if let Ok(Some(Ok(Shown::Ended))) = wait_deadline(poll, timeout) {
                return;
            }
        }
    }
    detach();
}
