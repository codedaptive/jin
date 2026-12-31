use super::{save_receipt_state::save_receipt_state, Memory};
use cjin_store::{CallerEnv, Held, Receipt};

impl Memory {
    pub(super) fn save_receipt_entry(
        &self, receipt: &Receipt, env: Option<&CallerEnv>, config_digest: Option<&str>,
    ) -> Result<String, String> {
        self.access_holding("save_receipt", |state, _, _| {
            if let Some(why) = env.and_then(cjin_store::refused_caller_env) {
                return Err(why);
            }
            let id = save_receipt_state(state, receipt, &self.8)?;
            if let Some(env) = env {
                state.receipt_envs.insert(id.clone(), env.clone());
            }
            if let Some(digest) = config_digest {
                state.receipt_configs.insert(id.clone(), digest.into());
            } else {
                state.receipt_configs.remove(&id);
            }
            Ok((id.clone(), Held { receipts: vec![id], ..Held::default() }, true))
        })
    }
}
