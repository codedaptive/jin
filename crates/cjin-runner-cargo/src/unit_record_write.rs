use super::{record_path, Path, Trace, UnitRecord};
use std::io;
use tempfile::NamedTempFile;

impl UnitRecord {
    pub(crate) fn write(&self, image: &Path) -> io::Result<()> {
        let trace = match self.trace {
            Trace::Traced => "traced",
            Trace::Untraced => "untraced",
        };
        let rows: Vec<_> = self.rows.iter().map(|r| [&r.kind, &r.name, &r.hash]).collect();
        let mut file = NamedTempFile::new_in(image.parent().unwrap_or(Path::new(".")))?;
        serde_json::to_writer(&mut file, &serde_json::json!({
            "unit": self.unit, "artifact": self.artifact, "trace": trace,
            "rows": rows, "readers": self.readers,
        }))?;
        file.persist(record_path(image))?;
        Ok(())
    }
}
