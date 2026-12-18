pub(crate) fn fresh_error(top: &std::path::Path, error: cjin_ting::TingError) -> String {
    match error {
        cjin_ting::TingError::Other(msg) if !msg.contains("was stopped at the bound") => {
            format!("3:Ting's answer cannot be used ({msg}). Run ccting sync {}, then prove again.", top.display())
        }
        other => format!("3:{other}"),
    }
}
