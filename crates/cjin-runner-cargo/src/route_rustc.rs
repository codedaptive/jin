use crate::rustc_argv::rustc_argv;
use std::env;
use std::ffi::OsString;
use std::path::Path;

pub fn route_rustc(args: Vec<OsString>) -> i32 {
    let (Some(top), Ok(cwd)) = (env::var_os("CJIN_RUSTC_ROUTE"), env::current_dir()) else {
        return 1;
    };
    let caller = env::var_os("CJIN_CALLER_RUSTC_WRAPPER").unwrap_or_default();
    let command = match rustc_argv(args, &cwd, Path::new(&top), caller, |path| crate::cargo_path(path, plain_path::canonical)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let mut argv = command.into_iter();
    let Some(program) = argv.next() else { return 1 };
    let mut cmd = procio::Cmd::new(program);
    cmd.args = argv.collect();
    cmd.env_remove = ["CJIN_RUSTC_ROUTE", "CJIN_CALLER_RUSTC_WRAPPER"].map(Into::into).into();
    procio::command_for(&cmd, None, &[], false).status().ok().and_then(|status| status.code()).unwrap_or(1)
}
