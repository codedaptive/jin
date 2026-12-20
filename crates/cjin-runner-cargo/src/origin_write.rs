use super::origin::{Origin, ORIGIN};
use std::{fs, io, path::Path};

impl Origin {
    pub(super) fn write(&self, folder: &Path) -> io::Result<()> {
        let mut text = format!("{}\n{}\n{}\n", self.commit, self.top.display(), self.target.display());
        if let Some(sources) = &self.sources {
            let mut object = serde_json::Map::new();
            for (package, rows) in sources {
                let triples = rows.iter().map(|r| serde_json::json!([r.kind, r.name, r.hash])).collect();
                object.insert(package.clone(), serde_json::Value::Array(triples));
            }
            text.push_str(&serde_json::Value::Object(object).to_string());
            text.push('\n');
        }
        fs::write(folder.join(ORIGIN), text)
    }
}
