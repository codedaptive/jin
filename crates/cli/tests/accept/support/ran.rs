/// What one program run gave back.
pub struct Ran {
    /// The exit code; None when the program was killed by a signal or stopped at the time limit.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// How much of each stream `shown` keeps: enough to see why, short enough for one report line.
const SHOWN_CHARS: usize = 300;

impl Ran {
    /// The exit code and the start of each stream, for a check's "saw".
    pub fn shown(&self) -> String {
        let code = self.code.map_or("killed or timed out".to_string(), |c| format!("exit {c}"));
        let start = |s: &str| s.chars().take(SHOWN_CHARS).collect::<String>();
        format!("{code}, stdout: {}, stderr: {}", start(&self.stdout), start(&self.stderr))
    }
}
