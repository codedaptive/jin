use cjin_rows::Row;

#[derive(Clone, Debug)]
pub(crate) struct Compiled {
    pub library: Option<Vec<Row>>,
    pub script: Option<Vec<Row>>,
}
