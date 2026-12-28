use crate::Uncollected;
use cjin_rows::Row;

#[derive(Default)]
pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
    pub uncollected: Vec<Uncollected>,
}
