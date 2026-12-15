use crate::Receipt;
use sha2::{Digest, Sha256};

impl Receipt {
    /// SHA-256 of length-prefixed fields and counted lists, independent of list order, and of what the receipt stands for.
    pub fn id(&self) -> String {
        let mut hash = Sha256::new();
        for field in [&self.node, &self.level, &self.code] {
            append(&mut hash, field);
        }
        for map in [&self.files, &self.outside] {
            hash.update(map.len().to_string());
            hash.update(b":");
            for (path, state) in map {
                append(&mut hash, path);
                append(&mut hash, state);
            }
        }
        let mut tests: Vec<_> = self.tests.iter().collect();
        tests.sort_unstable();
        hash.update(tests.len().to_string());
        hash.update(b":");
        for test in tests {
            for field in [&test.test, &test.result, &test.outcome] {
                append(&mut hash, field);
            }
        }
        let mut children: Vec<_> = self.children.iter().collect();
        children.sort_unstable();
        hash.update(children.len().to_string());
        hash.update(b":");
        for id in children {
            append(&mut hash, id);
        }
        append(&mut hash, if self.complete { "complete" } else { "partial" });
        format!("{:x}", hash.finalize())
    }
}

fn append(hash: &mut Sha256, field: &str) {
    hash.update(field.len().to_string());
    hash.update(b":");
    hash.update(field);
}
