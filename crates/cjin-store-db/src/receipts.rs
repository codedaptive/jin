use super::predicates::{all_eq, eq};
use super::{Database, RECEIPTS};
use ccsrv_db::persistence_kit::{Column, OrderClause};
use ccsrv_db::{text_of, Db};
use cjin_store::{CallerEnv, Receipt, Receipts, States};

impl Receipts for Database {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.save_receipt_rows(receipt, None, None, None)
    }

    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.save_receipt_with_commit(receipt, env, None, None)
    }

    fn save_receipt_with_commit(
        &self, receipt: &Receipt, env: &CallerEnv, config: Option<&str>, commit: Option<&str>,
    ) -> Result<String, String> {
        self.save_receipt_rows(receipt, Some(env), config, commit)
    }

    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        self.save_receipt_with_commit(receipt, env, Some(config_digest), None)
    }

    fn receipt_commits_of(&self, node: &str, level: &str) -> Result<Vec<(String, Option<String>)>, String> {
        self.read_receipt_commits(node, level)
    }

    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        self.read_config_digest(id)
    }

    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        self.read_caller_env(id)
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt("receipt", eq("receipts", "id", id))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt("receipt_for", all_eq("receipts", &[("node", node), ("level", level), ("code", code)]))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        self.check("latest_receipt", std::time::Instant::now())?;
        if self.1 < RECEIPTS {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        let rows = self.read("latest_receipt", |store| {
            store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| self.failure("latest_receipt", e))?;
        match rows.first() {
            Some(row) => self.receipt(&text_of(row, "id")),
            None => Ok(None),
        }
    }

    fn latest_states(&self, node: &str, level: &str) -> Result<Option<States>, String> {
        self.check("latest_states", std::time::Instant::now())?;
        if self.1 < RECEIPTS {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        let rows = self.read("latest_states", |store| {
            store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| self.failure("latest_states", e))?;
        Ok(rows.first().and_then(super::decode_states::decode_states))
    }
}
