use cjin_rows::Row;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chain {
    Rows(Vec<Row>),
    NoChain,
    CannotTell,
}
