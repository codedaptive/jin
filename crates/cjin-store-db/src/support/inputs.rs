use super::predicates::{values, Values};
use cjin_rows::{program_hash, Row};
use std::collections::{HashMap, HashSet};

pub(crate) struct Inputs {
    pub(crate) start: usize,
    pub(crate) positions: HashMap<Row, usize>,
    pub(crate) added: Vec<Row>,
    pub(crate) sets: HashMap<String, Vec<usize>>,
    pub(crate) links: Vec<Values>,
    pub(crate) groups: HashSet<(String, String)>,
}

impl Inputs {
    pub fn link(&mut self, scope: &str, owner: &str, key: &str, rows: &[Row]) -> Result<(), String> {
        if scope == "group" && !self.groups.insert((owner.into(), key.into())) {
            return Ok(());
        }
        let mut members = Vec::with_capacity(rows.len());
        for row in rows {
            let id = match self.positions.get(row) {
                Some(&id) => id,
                None => {
                    let id = self.start + self.added.len();
                    self.positions.insert(row.clone(), id);
                    self.added.push(row.clone());
                    id
                }
            };
            members.push(id);
        }
        members.sort_unstable();
        members.dedup();
        let data = serde_json::to_string(&members).map_err(|e| e.to_string())?;
        let digest = program_hash(data.as_bytes());
        self.sets.entry(digest.clone()).or_insert(members);
        self.links.push(values(&[("scope", scope), ("owner", owner), ("key", key), ("digest", &digest)], &[]));
        Ok(())
    }
}
