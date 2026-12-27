#![cfg(unix)]
use super::fixture::Repo;
use std::process::Command;

pub(super) fn left_running(repo: &Repo) -> Vec<String> {
    let home = repo.root.parent().unwrap();
    let own = home.parent().unwrap();
    let shown = home.display().to_string();
    let out = Command::new("ps").args(["-A", "-o", "pid=,ppid=,command="]).output().unwrap();
    let mut left: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains(&shown)).map(String::from).collect();
    let listed: Vec<i32> = left.iter().filter_map(|line| line.split_whitespace().next()?.parse().ok()).collect();
    let owned = scratch_procs::running_under(own, home).unwrap();
    left.extend(owned.into_iter().filter(|pid| !listed.contains(pid)).map(|pid| format!("{pid} (working folder under {shown})")));
    let _ = scratch_procs::end_owned(own, home);
    left
}
