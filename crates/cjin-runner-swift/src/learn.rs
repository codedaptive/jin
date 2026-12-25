use std::path::Path;

pub(crate) fn learn(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    let command = crate::cmd::cmd(program, args, cwd);
    cjin_runner::run_build(&command, "listing-timeout")
}
