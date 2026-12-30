use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LISTED_AGAIN};
use crate::reads::later_time::later_time;
use super::inputs::Inputs;
use super::owner_words::owner_words;
use super::predicates::*;
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use cjin_store::{Held, UnsettledListingOutcome};

pub(crate) struct SaveListed<'a> {
    source: &'a str,
    key: &'a str,
    inventory: Values,
    files: Option<Values>,
}

impl Database {
    pub(super) fn save_listed(
        &self, call: &str, source: &str, key: &str, rows: &[Row], outcome: UnsettledListingOutcome<'_>,
    ) -> Result<(), String> {
        self.refuse_read_only(call)?;
        self.marked()?;
        self.publish(call, std::time::Instant::now(), || rows.to_vec(), |inputs| {
            Self::prepare_listing(inputs, source, key, rows, outcome)
        }, |store, listing, unread| {
            let Some(time) = later_time(store, source, key, unread)? else { return Ok(None) };
            if !tests_readable(store, source, key, unread)? {
                return Ok(None);
            }
            Ok(Some(listing.at(time)))
        }, |store, listing, replaced| {
            let listed = listing.write(store)?;
            let mut unread = vec![];
            let swept = crate::pruning::sweep_sets::sweep_sets(store, replaced.clone(), &mut unread);
            self.meet(unread);
            swept?;
            Ok(Held { listings: vec![listed], ..Held::default() })
        }).map_err(|e| self.failure(call, e))
    }

    pub(crate) fn prepare_listing<'a>(
        inputs: &mut Inputs, source: &'a str, key: &'a str, rows: &[Row], outcome: UnsettledListingOutcome<'_>,
    ) -> Result<SaveListed<'a>, String> {
        let (listed, test_files) = match outcome {
            UnsettledListingOutcome::Listed { tests, ignored, needs_features, test_files } => {
                (serde_json::to_string(&(tests, ignored, needs_features)), test_files)
            }
            UnsettledListingOutcome::Failed { failure } => {
                let none: &[String] = &[];
                (serde_json::to_string(&(none, none, None::<()>, failure)), &[][..])
            }
        };
        let listed = listed.map_err(|e| e.to_string())?;
        let files = if test_files.is_empty() {
            None
        } else {
            let files = serde_json::to_string(test_files).map_err(|e| e.to_string())?;
            Some(values(&[("source", source), ("key", key), ("files", &files)], &[]))
        };
        inputs.link("inventory", source, key, rows)?;
        Ok(SaveListed {
            source, key, files, inventory: values(&[("source", source), ("key", key), ("tests", &listed)], &[]),
        })
    }
}

impl SaveListed<'_> {
    pub(crate) fn at(mut self, time: i64) -> Self {
        self.inventory.insert("time".into(), TypedValue::Int(time));
        self
    }

    pub(crate) fn write(self, store: &dyn RowStore) -> Result<(String, String), DbError> {
        let identity = keys(&["source", "key"]);
        let owner = [("source", self.source), ("key", self.key)];
        store.delete("inventory_rows", &all_eq("inventory_rows", &owner)).map_err(Db::kit)?;
        store.upsert("inventory", self.inventory, &identity).map_err(Db::kit)?;
        if let Some(files) = self.files {
            store.upsert("inventory_files", files, &identity).map_err(Db::kit)?;
        } else {
            store.delete("inventory_files", &all_eq("inventory_files", &owner)).map_err(Db::kit)?;
        }
        Ok((self.source.into(), self.key.into()))
    }
}

fn tests_readable(store: &dyn RowStore, source: &str, key: &str, unread: &mut Vec<Unmet>) -> Result<bool, DbError> {
    let which = all_eq("inventory", &[("source", source), ("key", key)]);
    let rows = store.query_projected("inventory", &["tests"], Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(true) };
    let Err(reason) = row.text_in("tests", "tests") else { return Ok(true) };
    let identity = [source, key].map(|part| Some(TypedValue::Text(part.into()))).into();
    unread.push(unread_stored("inventory", identity, &owner_words("inventory", source), LISTED_AGAIN, &reason));
    Ok(false)
}
