use std::process::Command;

pub fn cjin_under_test(scratch: &Command) -> Command {
    let mut command = Command::new(std::env::var_os("CJIN_BIN").unwrap_or_else(|| scratch.get_program().into()));
    for (var, value) in scratch.get_envs() {
        match value {
            Some(value) => command.env(var, value),
            None => command.env_remove(var),
        };
    }
    command
}
