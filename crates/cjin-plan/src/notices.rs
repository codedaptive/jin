//! Explain which stored observations need fresh evidence.
use super::Plan;
impl Plan {
    /// Explain a change of evidence without making Jin's release number an input.
    pub fn upgrade_notice(&self) -> Option<String> {
        let mut notices = Vec::new();
        if self.python_reopened > 0 {
            notices.push(format!("Reopened {} pytest cases recorded without a Python environment fingerprint. Run cjin prove --record.", self.python_reopened));
        }
        if self.reopened > 0 {
            notices.push(format!(
                "Cargo now traces build inputs for test binaries and workspace programs. Reopened {} {}.",
                self.reopened, if self.reopened == 1 { "test" } else { "tests" }
            ));
        }
        (!notices.is_empty()).then(|| notices.join(" "))
    }
    /// Names the changed rows and the command that authorizes the environment batch (detail §6.3).
    pub fn environment_refusal(&self) -> Option<String> {
        self.environment_only.then(|| {
            self.environment.iter().map(|((row, old, new), n)| {
                format!(r#"{row} changed from {old} to {new}; {n} units need a run. cjin prove --tool-changed --because "<reason>""#)
            }).collect::<Vec<_>>().join("\n")
        })
    }
}

/// Jin 2.0.9 held login shells indefinitely on unchanged inputs. Retry its old
/// diagnosis now that the tracer makes a copy. Keep actual copy failures held.
pub(super) fn obsolete_refusal(reason: &str) -> bool {
    reason.contains(": the tracer could not see /usr/libexec/path_helper (Protected).")
}
