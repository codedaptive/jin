use cjin_rows::{session, Row, ENV};

pub(crate) fn missing_env<'a>(names: &'a [String], rows: &[Row], pytest: bool) -> Option<&'a str> {
    names.iter().map(String::as_str).find(|&name| {
        !(pytest && session::lookup(name))
            && !rows.iter().any(|row| row.name == name && matches!(row.kind.as_str(), ENV | session::READ))
    })
}
