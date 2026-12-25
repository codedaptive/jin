// codechi:test zit
mod common;

use common::{batch, shell, TempDir};
use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::path::Path;
use std::time::Duration;

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(600);
    spec.limit = Some(Duration::from_secs(60));
    spec.kill_grace = Duration::from_secs(1);
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
fn run_clean_removes_scratch_home_after_exit_or_limit() {
    for (name, script, windows_lines, limit, expected) in [
        (
            "exit",
            "printf '%s\\n' \"$HOME\"; echo x > \"$HOME/f\" && cat \"$HOME/f\" && printf '%s\\n' \"$TMPDIR\" && cd \"$HOME\" && pwd -P",
            &["echo %USERPROFILE%", "echo x>\"%USERPROFILE%\\f\"", "type \"%USERPROFILE%\\f\"", "echo %TEMP%"][..],
            Duration::from_secs(60),
            Outcome::Exited { code: 0 },
        ),
        (
            "limit",
            "printf '%s\\n' \"$HOME\"; echo x > \"$HOME/f\" || exit 1; exec sleep 30",
            &["echo %USERPROFILE%", "echo x>\"%USERPROFILE%\\f\" || exit /b 1", "ping -n 30 127.0.0.1 >nul"][..],
            Duration::from_secs(1),
            Outcome::OverLimit,
        ),
    ] {
        let dir = TempDir::new();
        let mut cmd = if cfg!(windows) { batch(&dir, name, windows_lines) } else { shell(script, "") };
        cmd.cwd = Some(dir.0.clone());
        let mut run_spec = spec(cmd, &dir);
        run_spec.limit = Some(limit);
        let mut keep = vec!["PATH".into()];
        if cfg!(windows) {
            keep.extend(["SYSTEMROOT".into(), "COMSPEC".into(), "PATHEXT".into()]);
        }
        let clean = CleanRun { keep_env: Some(keep), scratch_home: true };
        let report = run_clean(&run_spec, &clean);
        assert_eq!(report.outcome, expected, "{name}");
        assert!(dir.path("output.log").is_file(), "{name}");
        let log = fs::read_to_string(dir.path("output.log")).unwrap();
        let mut lines = log.lines();
        let home = Path::new(lines.next().unwrap());
        let fields: Vec<_> = home.file_name().unwrap().to_str().unwrap().strip_prefix("jin-home-").unwrap().split('-').collect();
        assert_eq!(fields.len(), 4, "{name}: {log}");
        assert_eq!(fields[0], std::process::id().to_string(), "{name}");
        assert_eq!(fields[1], procio::own_start().to_string(), "{name}");
        assert!(home.is_absolute(), "{name}: {log}");
        let home_var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        assert_ne!(Some(home.as_os_str()), std::env::var_os(home_var).as_deref(), "{name}");
        assert!(!home.exists(), "{name}: {}", home.display());
        if name == "exit" {
            assert_eq!(lines.next(), Some("x"), "{name}");
            assert_eq!(lines.next().map(Path::new), Some(home.join("tmp").as_path()), "{name}");
            if !cfg!(windows) {
                assert_eq!(lines.next().map(Path::new), Some(home), "{name}: {log}");
            }
        }
        assert_eq!(lines.next(), None, "{name}: {log}");
    }
}
