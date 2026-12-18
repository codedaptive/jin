use cjin_ting::TingError;

pub(crate) fn ting_refusal(error: TingError) -> String {
    match error {
        TingError::NotYet { .. } => format!("4:{error}"),
        TingError::Other(msg) if msg.contains("because Jin was told to stop") => msg,
        TingError::Other(msg) if msg.contains("was stopped at the bound") => {
            format!("4:the bound passed before the first test could be launched; 0 test runs started. {msg}")
        }
        _ => format!("3:{error}"),
    }
}
