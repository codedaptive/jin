use crate::draft_outcome::DraftOutcome;
use cjin_rows::Row;

pub(crate) struct DraftInventory {
    pub(crate) key: String,
    pub(crate) rows: Vec<Row>,
    pub(crate) outcome: DraftOutcome,
}
