use std::process::ExitStatus;
use std::time::Duration;

pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    pub bounded: bool,
    pub told: bool,
    pub held: bool,
}

impl Ended {
    pub(crate) fn from_drained(
        program: &str, status: Option<ExitStatus>, drained: crate::Drained, limit: Duration, bounded: bool, told: bool,
    ) -> Self {
        let held = drained.held && status.is_some();
        if held {
            crate::held_open(program);
        }
        Self {
            status,
            stdout: String::from_utf8_lossy(&drained.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&drained.stderr).into_owned(),
            limit,
            bounded,
            told,
            held,
        }
    }

    pub fn output(self, what: &str) -> Result<String, String> {
        match self.status {
            Some(status) if status.success() => Ok(self.stdout),
            Some(status) => {
                let text = format!("{}\n{}", self.stdout, self.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
                Err(format!("{what} exited with {status}:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
            }
            None if self.told => Err(crate::told_to_stop(what)),
            None if self.bounded => Err(format!(
                "{what} was stopped at the bound --within gave this invocation, with every process it started. Give a \
                 larger --within, or none."
            )),
            None => Err(format!(
                "4:{what} was stopped at the {} s deadline, with every process it started.",
                self.limit.as_secs()
            )),
        }
    }

    pub(crate) fn too_late() -> Option<Ended> {
        let (limit, bounded) = crate::build_limit();
        let told = crate::stop_requested();
        (told || (bounded && limit.is_zero())).then(|| Ended {
            status: None, stdout: String::new(), stderr: String::new(), limit, bounded, told, held: false,
        })
    }
}
