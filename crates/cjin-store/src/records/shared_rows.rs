use cjin_rows::Row;
use std::ops::Deref;
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SharedRows(Arc<[Row]>);

impl Deref for SharedRows {
    type Target = [Row];

    fn deref(&self) -> &[Row] {
        &self.0
    }
}

impl From<Vec<Row>> for SharedRows {
    fn from(rows: Vec<Row>) -> Self {
        Self(rows.into())
    }
}

impl<'a> IntoIterator for &'a SharedRows {
    type Item = &'a Row;
    type IntoIter = std::slice::Iter<'a, Row>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
