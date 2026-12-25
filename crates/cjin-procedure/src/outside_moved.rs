use cjin_rows::{never_equal, Row, RowSource, OUT};

pub(crate) fn outside_moved(rows: &dyn RowSource, path: &str, hash: &str) -> bool {
    never_equal(hash) || rows.current(&Row::new(OUT, path, hash)) != hash
}
