use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::RecordTime;
use std::collections::HashMap;

pub(super) type Groups<'a> = HashMap<&'a str, (Vec<&'a StorageRow>, Vec<(RecordTime, &'a str)>)>;
