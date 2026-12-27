// codechi:test zit
mod common;

use common::{batch, shell, TempDir};
use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use std::sync::Mutex;

static HOME_LOCK: Mutex<()> = Mutex::new(());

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
fn run_clean_records_when_a_start_fails() {
    let _lock = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(unix)]
    let rows = [
        ("missing program", "/no/such/dir/procio-start-fault", Outcome::NotInstalled, true),
        ("successful start", "/usr/bin/true", Outcome::Exited { code: 0 }, false),
    ];
    #[cfg(windows)]
    let rows = [("missing program", r"C:\no\such\dir\procio-start-fault.exe", Outcome::NotInstalled, true)];
    let prefix = format!("jin-home-{}-{}-", std::process::id(), procio::own_start());
    let homes = || fs::read_dir(std::env::temp_dir()).unwrap().map(|entry| entry.unwrap().file_name())
        .filter(|name| name.to_string_lossy().starts_with(&prefix)).collect::<std::collections::BTreeSet<_>>();
    for (name, program, outcome, failed) in rows {
        let homes_before = homes();
        let dir = TempDir::new();
        let run_spec = spec(Cmd::new(program), &dir);
        let clean = CleanRun { keep_env: Some(vec!["PATH".into()]), scratch_home: true };
        let before = Instant::now();
        let report = run_clean(&run_spec, &clean);
        let after = Instant::now();
        assert!(homes().is_subset(&homes_before), "{name}: scratch home left behind");
        assert_eq!(report.outcome, outcome, "{name}");
        match (report.start_failed, failed) {
            (Some(met), true) => assert!((before..=after).contains(&met), "{name}: {met:?}"),
            (None, false) => {}
            (actual, _) => panic!("{name}: unexpected start failure {actual:?}"),
        }
    }
}

#[cfg(unix)]
#[test]
fn run_clean_reports_unusable_temp_folder_without_launching() {
    let Some(root) = std::env::var_os("PROCIO_BROKEN_TEMP_ROOT") else {
        let dir = TempDir::new();
        let file = dir.path("not-a-directory");
        fs::write(&file, b"").unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("PROCIO_BROKEN_TEMP_ROOT", &dir.0)
            .env("TMPDIR", file)
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        return;
    };
    let root = Path::new(&root);
    let folder = root.join("not-a-directory");
    let error = fs::create_dir(folder.join("probe")).unwrap_err();
    let mut cmd = shell(": > launched", "");
    cmd.cwd = Some(root.to_owned());
    let report = run_clean(
        &RunSpec::new(cmd, root.join("output.log")),
        &CleanRun { keep_env: None, scratch_home: true },
    );
    assert_eq!(report.no_temp_folder, Some(procio::NoTempFolder {
        folder, kind: error.kind(), message: error.to_string(),
    }));
    assert!(matches!(report.outcome, Outcome::CouldNotStart { .. }));
    assert!(!root.join("launched").try_exists().unwrap());
}

#[test]
fn run_clean_removes_scratch_home_after_exit_or_limit() {
    let _lock = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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
