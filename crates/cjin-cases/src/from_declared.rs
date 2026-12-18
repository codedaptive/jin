use crate::declared::Declared;
use crate::zone_table::ZoneTable;
use crate::{JinConfig, ZoneConfig};
use std::collections::BTreeSet;

impl From<Declared> for JinConfig {
    fn from(declared: Declared) -> Self {
        let mut shared = BTreeSet::new();
        let mut zones = Vec::with_capacity(declared.zones.len());
        for ZoneTable { name, paths, shared: is_shared } in declared.zones {
            if is_shared {
                shared.insert(name.clone());
            }
            zones.push(ZoneConfig { name, paths });
        }
        Self {
            runners: declared.runners,
            levels: declared.levels,
            zones,
            shared,
            outside: declared.outside,
            caller_env: declared.caller_env,
            tools: declared.tools,
            platforms: declared.platforms,
            feedback: declared.feedback,
        }
    }
}
