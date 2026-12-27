use super::{cleared::cleared, decode::decode, output_rows::output_rows, output_text::output_text, sets_of::sets_of};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{int_of, DbError};
use cjin_store::{pooled_forgettable, Observation, Recorded};
use std::collections::{HashMap, HashSet};
use std::ptr::from_ref;

impl Database {
    pub(crate) fn rows_to_clear(
        &self, store: &dyn RowStore, test: &str, groups: Vec<(bool, Vec<StorageRow>)>,
    ) -> Result<Vec<StorageRow>, DbError> {
        let mut rows = Vec::new();
        let mut outputs: HashMap<i64, StorageRow> = HashMap::new();
        let mut serials = Vec::new();
        let mut read = Vec::new();
        for (lost, mut group) in groups {
            group.retain(|row| !cleared(row));
            let sets = sets_of(store, &group)?;
            outputs.extend(output_rows(store, &group)?);
            let mut seen = Vec::new();
            for row in &group {
                let serial = int_of(row, "serial");
                let Ok(record) = decode(row, Some(&sets), outputs.get(&serial)) else { continue };
                serials.push(serial);
                seen.push(Recorded::Read(record));
            }
            read.push((lost, seen));
            rows.extend(group);
        }
        let serials: HashMap<_, _> = read.iter().flat_map(|(_, seen)| seen).zip(serials)
            .filter_map(|(record, serial)| match record {
                Recorded::Read(record) => Some((from_ref(record), serial)),
                Recorded::Damaged(_) => None,
            }).collect();
        let serial_of = |record: &Observation| serials.get(&from_ref(record)).copied();
        let mut chosen: HashSet<_> = pooled_forgettable(&self.8, test, &read, |record| {
            output_text(serial_of(record).and_then(|serial| outputs.get(&serial))).map(|text| Some(text.to_string()))
        }).map_err(DbError::Backend)?.into_iter().filter_map(serial_of).collect();
        rows.retain(|row| chosen.remove(&int_of(row, "serial")));
        Ok(rows)
    }
}
