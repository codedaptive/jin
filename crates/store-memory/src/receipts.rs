use super::{save_receipt_state::save_receipt_state, Memory};
use cjin_store::{CallerEnv, Receipt, Receipts};
use std::collections::BTreeSet;

impl Receipts for Memory {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.access("save_receipt", false, |state| {
            let id = save_receipt_state(state, receipt)?;
            state.receipt_configs.remove(&id);
            Ok(id)
        })
    }

    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.access("save_receipt", false, |state| {
            if let Some(why) = cjin_store::refused_caller_env(env) {
                return Err(why);
            }
            let id = save_receipt_state(state, receipt)?;
            state.receipt_envs.insert(id.clone(), env.clone());
            state.receipt_configs.remove(&id);
            Ok(id)
        })
    }

    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        self.access("save_receipt", false, |state| {
            if let Some(why) = cjin_store::refused_caller_env(env) {
                return Err(why);
            }
            let id = save_receipt_state(state, receipt)?;
            state.receipt_envs.insert(id.clone(), env.clone());
            state.receipt_configs.insert(id.clone(), config_digest.into());
            Ok(id)
        })
    }

    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        self.access("config_digest_of_receipt", true, |state| {
            Ok(state.receipt_configs.get(id).cloned())
        })
    }

    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        self.access("caller_env_of_receipt", true, |state| {
            Ok(state.receipts.iter().any(|(key, _)| key == id)
                .then(|| state.receipt_envs.get(id).cloned().unwrap_or_default()))
        })
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.access("receipt", true, |state| Ok(state.receipts.iter().find(|(key, _)| key == id).map(|(_, r)| r.clone())))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.access("receipt_for", true, |state| {
            Ok(state.receipts.iter().rev().find(|(_, r)| r.node == node && r.level == level && r.code == code)
                .map(|(_, r)| r.clone()))
        })
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        self.access("latest_receipt", true, |state| Ok(state.receipts.iter().rev().find(|(_, r)| r.node == node && r.level == level).map(|(_, r)| r.clone())))
    }
}

pub(super) fn remove_standing_on(receipts: &mut Vec<(String, Receipt)>, tests: &[&str]) -> BTreeSet<String> {
    let mut doomed: BTreeSet<String> =
        receipts.iter().filter(|(_, r)| r.tests.iter().any(|t| tests.contains(&t.test.as_str()))).map(|(id, _)| id.clone()).collect();
    loop {
        let above: Vec<String> = receipts.iter()
            .filter(|(id, r)| !doomed.contains(id) && r.children.iter().any(|c| doomed.contains(c)))
            .map(|(id, _)| id.clone()).collect();
        if above.is_empty() {
            break;
        }
        doomed.extend(above);
    }
    receipts.retain(|(id, _)| !doomed.contains(id));
    doomed
}
