use cjin_rows::Row;

pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
}
