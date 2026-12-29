use super::owner_words::owner_words;
use crate::{calls::unmet::unread_input, Database};
use ccsrv_db::persistence_kit::TypedValue::Text;
use cjin_rows::{old_startup_runner, Row, GROUP};

impl Database {
    pub(super) fn name_old_startups(&self, test: &str, rows: &[Row]) {
        for row in rows.iter().filter(|r| r.kind == GROUP && old_startup_runner(&r.name).is_some()) {
            self.meet(vec![unread_input("input_links", vec![Some(Text(test.into())), Some(Text(row.name.clone()))],
                &owner_words(GROUP, &row.name), "stored under an older key")]);
        }
    }
}
