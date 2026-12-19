use crate::Ended;

impl Ended {
    pub fn output(self, what: &str) -> Result<String, String> {
        if self.stopped {
            return Err(crate::told_to_stop(what));
        }
        match self.status {
            Some(status) if status.success() => Ok(self.stdout),
            Some(status) => {
                let text = format!("{}\n{}", self.stdout, self.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
                Err(format!("{what} exited with {status}:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
            }
            None if self.bounded => Err(format!(
                "4:{what} was stopped at the bound --within gave this invocation, with every process it started. Give a \
                 larger --within, or none."
            )),
            None => Err(format!("{what} was stopped after {} s", self.limit.as_secs())),
        }
    }
}
