use super::BuildRecord;
use crate::reads::encode_rows::encode_rows;
use cjin_rows::Row;

impl<'a> BuildRecord<'a> {
    pub(crate) fn reads(
        unit: &'a str, artifact: &'a str, rows: &[Row], stamp: Option<String>,
    ) -> Result<Self, String> {
        Ok(Self::Reads { unit, artifact, reads: encode_rows(rows)?, stamp })
    }
}
