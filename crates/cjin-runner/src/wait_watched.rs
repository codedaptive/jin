use crate::{stop_family::stop_family, Waited, Watch};
use std::process::Child;
use std::time::{Duration, Instant};

pub fn wait_watched(child: &mut Child, limit: Duration, quiet: Option<(&Watch, Duration)>) -> Result<Waited, String> {
    let end = Instant::now() + limit;
    let mut family = crate::Family::default();
    let mut next_look = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(Waited::Exited(status));
        }
        if crate::stop_requested() {
            #[cfg(unix)]
            crate::give_grace::give_grace(child, &mut family);
            stop_family(child, &mut family);
            return Ok(Waited::Stopped);
        }
        if Instant::now() >= end {
            stop_family(child, &mut family);
            return Ok(Waited::Limit);
        }
        if quiet.is_some_and(|(watch, most)| watch.quiet() >= most) {
            stop_family(child, &mut family);
            return Ok(Waited::Quiet);
        }
        if Instant::now() >= next_look {
            family.look(child.id());
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
