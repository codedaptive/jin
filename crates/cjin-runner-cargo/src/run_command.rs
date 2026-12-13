//! A build or listing command, untraced.

use std::path::Path;
use std::process::Command;

impl super::Cargo<'_> {
    /// Runs `program args` in `cwd` and returns its stdout, or Err with its stderr's last lines.
    pub(super) fn run_command(&self, program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
        let output = (self.output)(Command::new(program).args(args).current_dir(cwd)).map_err(|e| format!("{program}: {e}"))?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            let tail: Vec<&str> = err.lines().rev().take(15).collect();
            return Err(format!(
                "{program} {} failed:\n{}",
                args.join(" "),
                tail.into_iter().rev().collect::<Vec<_>>().join("\n")
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
