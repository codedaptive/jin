use super::{fault_log_path, repo_folder, write_faults, FileFaultLog, FAULTS_MET};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

static SAID: AtomicBool = AtomicBool::new(false);

pub(crate) fn flush_faults(elapsed: Duration) -> Option<String> {
    let faults = FAULTS_MET.take();
    if faults.is_empty() {
        return None;
    }
    let call_start = SystemTime::now() - elapsed;
    let failure = match fault_log_path(&|name: &str| std::env::var_os(name), cfg!(windows)) {
        None => Some("the tool fault log could not be written: no home folder".to_owned()),
        Some(path) => {
            let cwd = std::env::current_dir().unwrap_or_default();
            let folder = repo_folder(&cwd, &|folder: &Path| folder.join(".git").exists());
            write_faults(&FileFaultLog { path }, &faults, call_start, &version, &folder.display().to_string())
        }
    };
    failure.filter(|_| !SAID.swap(true, Ordering::Relaxed))
}

fn version(tool: &str) -> String {
    let build = match tool {
        "ccjin" => cjin_rows::jin_build(
            env!("CARGO_PKG_VERSION"), option_env!("CJIN_BUILD"), crate::exe_digest::exe_digest().as_deref(),
        ),
        _ => None,
    };
    build.as_deref().and_then(|build| build.strip_prefix("cjin ")).unwrap_or("unknown").to_owned()
}
