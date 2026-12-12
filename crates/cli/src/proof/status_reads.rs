use std::collections::BTreeMap;

use checks::Check;
use receipts::{ChangedFiles, CoverEntry, CoverRules, Dispute, Receipt, StoredReceipt};

use super::ReceiptRead;

type Changed<'a> = dyn Fn(&Receipt, Option<&[String]>, &BTreeMap<String, String>, &CoverRules) -> ChangedFiles + 'a;

pub struct StatusReads<'a> {
    pub disputed_tests: &'a dyn Fn(&Dispute) -> Vec<String>,
    pub entries: &'a dyn Fn() -> Result<&'a [CoverEntry], String>,
    pub receipt: &'a ReceiptRead<'a>,
    pub changed: &'a Changed<'a>,
    pub digest: &'a dyn Fn(&CoverEntry) -> String,
    pub anywhere: &'a dyn Fn(&Check) -> Vec<StoredReceipt>,
}
