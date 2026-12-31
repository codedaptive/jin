use cjin_runner::Uncollected;

#[derive(Default)]
pub(super) struct BinaryListings {
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
    pub uncollected: Vec<Uncollected>,
}

impl BinaryListings {
    pub(super) fn add(&mut self, prefix: &str, source: String, names: Result<Vec<(String, bool)>, String>) {
        match names {
            Err(output) => self.uncollected.push(Uncollected { path: source, output, unreadable: false }),
            Ok(names) => {
                for (name, skip) in names {
                    let id = format!("{prefix}::{name}");
                    if skip {
                        self.ignored.push(id);
                    } else {
                        self.tests.push(id);
                    }
                }
            }
        }
    }
}
