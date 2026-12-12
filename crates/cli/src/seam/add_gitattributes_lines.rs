use super::with_receipts_line::with_receipts_line;
use super::with_run_log_line::with_run_log_line;
use super::{GitattributesLine, SeamError};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn add_gitattributes_lines(top: &Path, local: bool) -> Result<(GitattributesLine, bool), SeamError> {
    let path = top.join(".gitattributes");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(cannot("read .gitattributes", &e)),
    };
    let (updated, done) = with_receipts_line(text.as_deref())
        .unwrap_or_else(|| (text.unwrap_or_default(), GitattributesLine::There));
    let union = if local { with_run_log_line(&updated) } else { None };
    let added = union.is_some();
    if added || done != GitattributesLine::There {
        std::fs::write(&path, union.unwrap_or(updated)).map_err(|e| cannot("write .gitattributes", &e))?;
    }
    Ok((done, added))
}

fn cannot(what: &str, e: &std::io::Error) -> SeamError {
    SeamError::Broke(format!("could not {what}: {e}"))
}
