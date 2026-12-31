// codechi:test validation

use super::on_path::on_path;
use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn stand_in(dir: &Path, name: &str, real: &Path, answers: bool) -> (PathBuf, PathBuf) {
    fs::create_dir_all(dir).unwrap();
    let program = dir.join(format!("{name}{EXE_SUFFIX}"));
    fs::copy(env!("CARGO_BIN_EXE_cjin-stand-in"), &program).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::write(dir.join("real"), real.to_str().unwrap()).unwrap();
    if answers {
        fs::write(dir.join("answers"), "").unwrap();
    }
    (program, dir.join("calls.log"))
}

#[test]
fn stand_in_logs_its_call_and_answers_as_the_real_program_does() {
    struct Row {
        case: &'static str,
        real: &'static str,
        answers: bool,
        hide: Option<&'static str>,
        args: &'static [&'static str],
        code: i32,
        check: fn(&str, &str),
    }
    let rows = [
        Row {
            case: "passthrough",
            real: "git",
            answers: false,
            hide: None,
            args: &["--version"],
            code: 0,
            check: |stdout, _| assert!(stdout.starts_with("git version"), "{stdout}"),
        },
        Row {
            case: "hidden group",
            real: "python3",
            answers: true,
            hide: Some("a"),
            args: &["-c", r#"print('{"groups":[{"path":"a"},{"path":"b"}]}')"#],
            code: 0,
            check: |stdout, log| {
                let answer: serde_json::Value = serde_json::from_str(stdout).unwrap();
                assert_eq!(answer, serde_json::json!({"groups": [{"path": "b"}]}));
                assert!(log.lines().nth(1).unwrap().starts_with("answered -c "), "{log}");
            },
        },
        Row {
            case: "exit code",
            real: "python3",
            answers: false,
            hide: None,
            args: &["-c", "import sys; sys.exit(3)"],
            code: 3,
            check: |stdout, _| assert_eq!(stdout, ""),
        },
    ];
    for row in rows {
        let home = tempfile::tempdir().unwrap();
        let (program, log) = stand_in(home.path(), row.real, &on_path(row.real), row.answers);
        if let Some(path) = row.hide {
            fs::write(home.path().join("hide"), path).unwrap();
        }
        let mut command = std::process::Command::new(program);
        if row.real == "git" {
            procio::clear_git_overrides(&mut command);
            command.arg("-C").arg(home.path());
        }
        let out = command.args(row.args).output().unwrap();
        assert_eq!(out.status.code(), Some(row.code), "{}: {out:?}", row.case);
        let log = fs::read_to_string(log).unwrap();
        if row.real == "git" {
            assert_eq!(log, format!("-C {} --version\n", home.path().display()));
        }
        (row.check)(&String::from_utf8(out.stdout).unwrap(), &log);
    }
}
