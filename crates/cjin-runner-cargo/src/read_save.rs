use cjin_rows::Row;
use std::collections::BTreeMap;

pub(super) enum ReadSave {
    Kept { unit: String, artifact: String, rows: Vec<Row> },
    Held { unit: String, artifact: String, rows: Vec<Row>, readers: BTreeMap<String, String> },
}
