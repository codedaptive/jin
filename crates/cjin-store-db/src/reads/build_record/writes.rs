use super::BuildRecord;

impl<'a> BuildRecord<'a> {
    pub(crate) fn writes(unit: &'a str, files: &[String]) -> Result<Self, String> {
        Ok(Self::Writes { unit, files: serde_json::to_string(files).map_err(|e| e.to_string())? })
    }
}
