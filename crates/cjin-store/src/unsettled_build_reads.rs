use cjin_rows::Row;

#[derive(Clone, Copy)]
pub struct UnsettledBuildReads<'a> {
    pub unit: &'a str,
    pub artifact: &'a str,
    pub rows: &'a [Row],
}
