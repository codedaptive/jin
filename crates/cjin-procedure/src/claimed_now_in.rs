use crate::claimed::file_now;
use crate::code_zones::code_zones;
use cjin_cases::JinConfig;
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, CLAIM, NODE};

pub fn claimed_now_in(states: &FileStates, rows: &dyn RowSource, config: &JinConfig, row: &Row) -> Option<String> {
    match row.kind.as_str() {
        CLAIM => Some(file_now(states, rows, &row.name)),
        NODE => {
            let mut shared = Vec::new();
            let mut zones = std::collections::BTreeMap::new();
            for zone in &config.zones {
                let id = format!("zone:{}", zone.name);
                if config.is_shared(&zone.name) {
                    shared.push(id.clone());
                }
                zones.insert(id, &zone.paths);
            }
            shared.sort();
            let mut paths = Vec::new();
            for id in code_zones(&row.name, &shared) {
                paths.extend(zones.get(&id)?.iter().map(|p| p.trim_end_matches('/').to_string()));
            }
            Some(states.code_hash(&paths))
        }
        _ => None,
    }
}
