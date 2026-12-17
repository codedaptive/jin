//! Waiting for Ting to catch up with the working tree before refusing its answer (rulings 27 and 92).
use crate::CliTing;
use cjin_ting::TingError;
use std::time::{Duration, Instant};

/// How long Jin waits for Ting to catch up before it refuses (ruling 92).
pub const CATCH_UP: Duration = Duration::from_secs(30);

impl CliTing {
    /// `ccting checkpoint --json <top>`; while Ting says it is behind, `ccting sync <top>` and the question again, for
    /// up to its catch-up time (`CATCH_UP` unless set) and never past the invocation's deadline. Err with Ting's reasons only if it is still behind
    /// then (ruling 27); an uninitialized index is `NoIndex`.
    pub(crate) fn catch_up(&self) -> Result<(), TingError> {
        let until = Instant::now() + self.catch_up;
        let top = self.top.to_string_lossy().into_owned();
        loop {
            let Some(behind) = self.checkpoint()? else { return Ok(()) };
            if Instant::now() >= until || self.deadline.is_some_and(|end| Instant::now() + PAUSE >= end) {
                return Err(TingError::Other(behind));
            }
            self.call(&["sync", &top], None)?;
            std::thread::sleep(PAUSE);
        }
    }

    /// Ting's reasons its index is behind the working tree, None when it is fresh or cannot say (exit 2: an older Ting).
    fn checkpoint(&self) -> Result<Option<String>, TingError> {
        let top = self.top.to_string_lossy().into_owned();
        let (status, stdout, stderr) = self.call(&["checkpoint", "--json", &top], None)?;
        if stderr.contains("Ting not initialized in ") {
            return Err(TingError::NoIndex(self.top.clone()));
        }
        if status.code() == Some(2) {
            return Ok(None);
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&stdout) else {
            return if status.success() { Ok(None) } else { Err(TingError::Other(format!("{status}: {}", stderr.trim()))) };
        };
        let fresh = value.get("fresh").and_then(|v| v.as_bool()).unwrap_or(status.success());
        let pending = value.get("pending").and_then(|v| v.as_u64()).unwrap_or(0);
        if fresh && pending == 0 {
            return Ok(None);
        }
        let mut reasons: Vec<String> = value["completeness"]["reasons"].as_array().into_iter().flatten().filter_map(|r| {
            let kind = r.get("kind")?.as_str()?;
            let detail = r.get("detail").and_then(|d| d.as_str()).unwrap_or_default();
            Some(if detail.is_empty() { kind.to_string() } else { format!("{kind}: {detail}") })
        }).collect();
        if reasons.is_empty() {
            let detail = match pending {
                0 => "Ting's index has not caught up with the working tree".to_string(),
                1 => "1 file pending in Ting's index".to_string(),
                n => format!("{n} files pending in Ting's index"),
            };
            reasons.push(format!("stale: {detail}"));
        }
        Ok(Some(format!("{}; still behind after asking Ting to catch up (ccting sync) for up to {} s", reasons.join("; "), self.catch_up.as_secs())))
    }
}

/// The pause between one catch-up and the next question.
const PAUSE: Duration = Duration::from_millis(250);
