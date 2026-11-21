use procio::Cmd;

use crate::entries::EntriesError;

/// git's stdout when it exits 0. Not starting, or any other end, is `EntriesError::Git` naming the arguments, the
/// exit (a code, or a signal) and what git wrote to stderr.
pub(crate) fn run_git(cmd: &Cmd) -> Result<Vec<u8>, EntriesError> {
    let out = procio::run(cmd).map_err(|error| EntriesError::Git(error.to_string()))?;
    if out.code == Some(0) {
        return Ok(out.stdout);
    }
    let args = cmd.args.iter().map(|arg| arg.to_string_lossy()).collect::<Vec<_>>().join(" ");
    let exit = out.code.map_or_else(|| "killed by a signal".to_owned(), |code| format!("exit {code}"));
    Err(EntriesError::Git(format!("git {args}: {exit}: {}", String::from_utf8_lossy(&out.stderr).trim())))
}
