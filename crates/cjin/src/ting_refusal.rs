use cjin_ting::{NotReady, TingError};
use std::path::Path;

pub(crate) fn ting_refusal(top: &Path, error: TingError) -> String {
    match error {
        TingError::NotReady(r @ NotReady::TooOld(_)) => format!("3:{r}. Install Ting 1.0.1 or later, or set CJIN_CCTING to its path."),
        TingError::NotReady(r @ (NotReady::Missing | NotReady::NoIndex)) => format!("3:{r}."),
        TingError::NotReady(r) => format!(
            "4:Ting is not ready for {}: {r}: cannot run yet. Run the same command again once Ting is ready.", top.display()
        ),
        other => format!("4:{other}"),
    }
}
