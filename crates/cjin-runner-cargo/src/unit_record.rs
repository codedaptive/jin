use super::unit_trace::Trace;
use cjin_rows::Row;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[path = "unit_record_read.rs"]
mod read;
#[path = "unit_record_write.rs"]
mod write;

#[derive(Debug, PartialEq)]
pub(super) struct UnitRecord {
    pub(super) unit: String,
    pub(super) artifact: String,
    pub(super) trace: Trace,
    pub(super) rows: Vec<Row>,
    pub(super) readers: BTreeMap<String, String>,
}

fn record_path(image: &Path) -> PathBuf {
    let mut path = image.as_os_str().to_owned();
    path.push(".cjin-unit");
    path.into()
}
