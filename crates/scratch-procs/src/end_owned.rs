use std::path::Path;
#[cfg(unix)]
use std::thread::sleep;
#[cfg(unix)]
use std::time::{Duration, Instant};

#[cfg(unix)]
use crate::lsof_cwd::lsof_cwd;
#[cfg(unix)]
use crate::start_time::start_time;

#[cfg(unix)]
pub fn end_owned(own: &Path, folder: &Path) -> Result<usize, String> {
    let result = end(own, folder);
    match &result {
        Ok(n) if *n > 0 => {
            eprintln!("scratch-procs: ended {n} process(es) with a working folder under {}", folder.display())
        }
        Err(err) => eprintln!("scratch-procs: {err}"),
        Ok(_) => {}
    }
    result
}

#[cfg(not(unix))]
pub fn end_owned(_own: &Path, _folder: &Path) -> Result<usize, String> {
    Err("process teardown is unix only".to_owned())
}

#[cfg(unix)]
type Candidate = (i32, Option<String>);

#[cfg(unix)]
fn end(own: &Path, folder: &Path) -> Result<usize, String> {
    let candidates = crate::running_under(own, folder)?;
    let Some(canonical) = crate::scratch_folder::scratch_folder(own, folder)? else { return Ok(0) };
    let recorded: Vec<Candidate> = candidates.into_iter().map(|pid| (pid, start_time(pid))).collect();
    let mut signalled = signal_ours(&recorded, &canonical, libc::SIGTERM);
    let left = wait_gone(recorded);
    signalled.extend(signal_ours(&left, &canonical, libc::SIGKILL));
    let left = wait_gone(left);
    if !left.is_empty() {
        let pids: Vec<String> = left.iter().map(|(pid, _)| pid.to_string()).collect();
        return Err(format!(
            "processes still running with a working folder under {}: {}",
            canonical.display(),
            pids.join(", ")
        ));
    }
    signalled.sort_unstable();
    signalled.dedup();
    Ok(signalled.len())
}

#[cfg(unix)]
fn signal_ours(candidates: &[Candidate], folder: &Path, signal: libc::c_int) -> Vec<i32> {
    candidates
        .iter()
        .filter(|(pid, start)| start.as_deref().is_some_and(|start| still_ours(*pid, start, folder)))
        .filter(|(pid, _)| send(*pid, signal))
        .map(|(pid, _)| *pid)
        .collect()
}

#[cfg(unix)]
fn still_ours(pid: i32, start: &str, folder: &Path) -> bool {
    start_time(pid).as_deref() == Some(start)
        && lsof_cwd(Some(pid)).is_ok_and(|text| crate::owned_pids(&text, folder).contains(&pid))
}

#[cfg(unix)]
fn send(pid: i32, signal: libc::c_int) -> bool {
    // SAFETY: kill takes only scalar arguments; owned_pids returns pids above 1 only, so pid names one process.
    unsafe { libc::kill(pid, signal) == 0 }
}

#[cfg(unix)]
fn gone(pid: i32, start: Option<&str>) -> bool {
    // SAFETY: kill with signal 0 sends nothing and only reports whether pid exists; pid is above 1.
    let missing = unsafe { libc::kill(pid, 0) } != 0
        && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH);
    if missing {
        return true;
    }
    let Some(recorded) = start else { return false };
    start_time(pid).is_some_and(|fresh| fresh != recorded)
}

#[cfg(unix)]
fn wait_gone(mut left: Vec<Candidate>) -> Vec<Candidate> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        left.retain(|(pid, start)| !gone(*pid, start.as_deref()));
        if left.is_empty() || Instant::now() >= deadline {
            return left;
        }
        sleep(Duration::from_millis(50));
    }
}
