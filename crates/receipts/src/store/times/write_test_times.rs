use crate::directory::write_atomic;

use super::super::layout::{RESULTS, TIMES_SUFFIX, TMP_DIR};
use super::super::{is_receipt_id, ReceiptsMode, Store};
use super::{TestTime, TestTimesError};

impl Store {
    pub fn write_test_times(&self, id: &str, times: &[TestTime]) -> Result<(), TestTimesError> {
        if self.mode == ReceiptsMode::NotSettled {
            return Err(TestTimesError::NotSettled);
        }
        if !is_receipt_id(id) {
            return Err(TestTimesError::NotAReceiptId(id.to_owned()));
        }
        let target = self.base.join(RESULTS).join(format!("{id}.{TIMES_SUFFIX}"));
        let finite: Vec<_> = times.iter().filter(|time| time.wall_seconds.is_finite()).collect();
        let bytes = serde_json::to_vec_pretty(&finite).map_err(std::io::Error::other)?;
        write_atomic(&target, &bytes, &self.base.join(TMP_DIR))?;
        Ok(())
    }
}
