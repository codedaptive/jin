use cjin_ting::TingError;

pub(crate) fn ting_failed(error: TingError) -> String {
    match error {
        TingError::NotYet { .. } => format!("4:{error}"),
        TingError::Other(msg) if msg.contains("was stopped at the bound") => {
            format!("4:The bound --within set passed while Jin was asking Ting, so Jin cannot run yet ({msg}).")
        }
        _ => format!("3:{error}"),
    }
}
