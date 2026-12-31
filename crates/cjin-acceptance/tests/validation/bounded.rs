// codechi:test validation
use super::fixture::Repo;
use std::time::{Duration, Instant};

pub(super) fn bounded(repo: &Repo, within: &str) -> (serde_json::Value, i32, Duration) {
    let mut cmd = repo.cjin(&["prove", "--level", "zut", "--within", within, "--json"]);
    let started = Instant::now();
    let out = cmd.output().unwrap();
    let took = started.elapsed();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let report = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}{}", String::from_utf8_lossy(&out.stderr)));
    (report, out.status.code().unwrap_or(-1), took)
}
