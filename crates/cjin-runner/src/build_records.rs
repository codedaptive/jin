#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BuildRecords {
    pub reads: Vec<(String, String, Vec<cjin_rows::Row>)>,
    pub writes: Vec<(String, Vec<String>)>,
}
