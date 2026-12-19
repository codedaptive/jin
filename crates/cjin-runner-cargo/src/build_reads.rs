use super::{Cargo, Row};

impl Cargo<'_> {
    pub(super) fn build_reads(&self, unit: &str, hash: &str) -> Result<Option<Vec<Row>>, String> {
        if let Some(rows) = self.unkept.lock().unwrap_or_else(|e| e.into_inner()).get(&(unit.into(), hash.into())) {
            return Ok(Some(rows.clone()));
        }
        match self.reads {
            Some(store) => store.build_reads(unit, hash),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
#[path = "build_reads_tests.rs"]
mod tests;
