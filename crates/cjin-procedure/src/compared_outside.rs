use cjin_rows::RowSource;
use std::path::Path;

pub(crate) fn compared_outside(rows: &dyn RowSource, path: &str) -> bool {
    rows.declared_outside(Path::new(path)) || cjin_rows::unreadable_name(path)
}
