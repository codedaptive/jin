use crate::compared_outside::compared_outside;
use cjin_rows::{never_equal, Row, RowSource, OUT};

pub(crate) fn outside_moved(rows: &dyn RowSource, path: &str, hash: &str) -> bool {
    compared_outside(rows, path)
        && (never_equal(hash) || rows.current(&Row::new(OUT, path, hash)) != hash)
}
