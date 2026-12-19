use crate::tool_fault::tool_fault;
use cjin_ting::TingError;

pub(crate) fn ting_refusal(error: TingError) -> String {
    match error {
        TingError::NotYet { .. } => tool_fault("ting-not-ready", "the same command once Ting is ready, or a jin.toml written by hand", &error.to_string()),
        TingError::Other(msg) if msg.contains("because Jin was told to stop") => msg,
        TingError::Other(msg) if msg.contains("was stopped at the bound") => {
            tool_fault("no-progress", "a longer --within, or none",
                &format!("the bound passed before the first test could be launched; 0 test runs started. {msg}"))
        }
        _ => no_ting(std::path::Path::new("<top>"), &error.to_string()),
    }
}

pub(crate) fn no_ting(top: &std::path::Path, cause: &str) -> String {
    tool_fault("no-ting", &format!("ccting sync {}, then the same command, or a jin.toml written by hand", top.display()), cause)
}
