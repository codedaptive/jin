use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

struct Failure {
    code: i32,
    message: String,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Failure {
            code: 2,
            message: error.to_string(),
        }
    }
}

fn main() {
    let code = run().unwrap_or_else(|failure| {
        eprintln!("cjin-stand-in: {}", failure.message);
        failure.code
    });
    std::process::exit(code);
}

fn run() -> Result<i32, Failure> {
    let exe = std::env::current_exe()?;
    let folder = exe.parent().unwrap_or(Path::new("."));
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let words: Vec<_> = args.iter().map(|arg| arg.to_string_lossy()).collect();
    log(folder, &words.join(" "))?;

    let real = read_sidecar(&folder.join("real"))?;
    let mut command = Command::new(&real);
    command.args(&args);

    let hide = folder.join("hide");
    if !hide.exists() && !folder.join("answers").exists() {
        return finish(&mut command, &real);
    }

    let (path, file) = answer_file(folder)?;
    let code = finish(command.stdout(Stdio::from(file)), &real)?;
    let first = words.first().map_or("", |word| word.as_ref());
    log(folder, &format!("answered {first} {}", path.display()))?;

    let mut answer = fs::read(&path)?;
    if hide.exists() {
        answer = without_group(answer, &read_sidecar(&hide)?);
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&answer)?;
    stdout.flush()?;
    Ok(code)
}

fn log(folder: &Path, line: &str) -> io::Result<()> {
    OpenOptions::new()
        .append(true)
        .create(true)
        .open(folder.join("calls.log"))?
        .write_all(format!("{line}\n").as_bytes())
}

fn read_sidecar(path: &Path) -> Result<String, Failure> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text.trim().to_string()),
        Err(error) => Err(Failure {
            code: 2,
            message: format!("cannot read {}: {error}", path.display()),
        }),
    }
}

fn finish(command: &mut Command, real: &str) -> Result<i32, Failure> {
    match command.status() {
        Ok(status) => Ok(status.code().unwrap_or(1)),
        Err(error) => Err(Failure {
            code: 127,
            message: format!("cannot run {real}: {error}"),
        }),
    }
}

fn answer_file(folder: &Path) -> io::Result<(PathBuf, File)> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let path = folder.join(format!("answer-{}-{nanos}", std::process::id()));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    Ok((path, file))
}

fn without_group(answer: Vec<u8>, hidden: &str) -> Vec<u8> {
    let Ok(mut value) = serde_json::from_slice::<Value>(&answer) else {
        return answer;
    };
    let Some(groups) = value.get_mut("groups").and_then(Value::as_array_mut) else {
        return answer;
    };
    groups.retain(|group| group.get("path").and_then(Value::as_str) != Some(hidden));
    value.to_string().into_bytes()
}
