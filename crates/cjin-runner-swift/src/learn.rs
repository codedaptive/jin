use std::path::Path;

pub(crate) fn learn(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    cjin_runner::run_build(&cjin_runner::cmd(program, args, cwd, &[]), "listing-timeout")
}
