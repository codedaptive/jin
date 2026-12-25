use std::path::Path;
use std::process::Command;

pub fn stop_daemon(ting: impl Fn() -> Command, state: &Path) {
    let _ = ting().args(["daemon", "--stop"]).output();
    let status = match ting().args(["daemon", "status"]).output() {
        Ok(output) => {
            let code = output.status.code().map_or_else(|| "none".to_owned(), |code| code.to_string());
            let text: Vec<String> = [&output.stdout, &output.stderr]
                .into_iter()
                .map(|bytes| String::from_utf8_lossy(bytes).trim().to_owned())
                .filter(|text| !text.is_empty())
                .collect();
            format!("exit {code}: {}", text.join(" "))
        }
        Err(err) => format!("could not run: {err}"),
    };
    eprintln!("scratch-procs: daemon status for {}: {status}", state.display());
}
