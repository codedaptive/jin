//! Supply a known inventory through the store interface to isolate the verbs from discovery and tracing.
use super::*;
use ccsrv_db::OpenMode;
use cjin_rows::{Row, DECL, WT};
use cjin_store::{Batches, Inventories, Observations, SavedRun};
use cjin_store_db::{open_store, Database};

impl Fixture {
    pub(super) fn store(&self) -> Database {
        let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
        let path = self.0.join(repo.id);
        open_store(path.to_str().unwrap(), OpenMode::Write).unwrap()
    }

    /// Reuse fifty answers and give the next ten changed tests a full batch of estimated time.
    #[cfg(unix)]
    pub(super) fn seed_batch(&self, plan: &Value) {
        let db = self.store();
        let platform = Row::new(DECL, "platform", cjin_evaluator::platform());
        for (index, case) in plan["tests"].as_array().unwrap().iter().take(60).enumerate() {
            let test = case["test"].as_str().unwrap();
            if index < 50 {
                save(&db, test, "pass", platform.clone(), 20);
            } else {
                save(&db, test, "pass", Row::new(WT, "Cargo.toml", "old"), 30_000);
            }
        }
    }

    fn listed(&self, ids: &[&str]) -> Database {
        self.config("[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']");
        let db = self.store();
        let ids: Vec<_> = ids.iter().map(|id| id.to_string()).collect();
        let listing = [Row::new(DECL, "platform", cjin_evaluator::platform())];
        db.save_inventory("p:sample", "listing", &listing, &ids, &[]).unwrap();
        db.set_recorded(&cjin_evaluator::platform(), ids.len() as i64).unwrap();
        db
    }
}

fn save(db: &dyn Observations, test: &str, outcome: &str, row: Row, duration_ms: i64) -> String {
    db.save_run(&SavedRun {
        test,
        key: "key",
        rows: &[row],
        duration_ms,
        platform: &cjin_evaluator::platform(),
        outcome,
        output: "",
        caller: "fixture",
        imports: &[],
        group: None,
    })
    .unwrap()
}

#[test]
fn proven_returns_matching_result_ids_and_explains_missing_proof() {
    let fixture = Fixture::new();
    let db = fixture.listed(&["p:pass", "p:fail", "p:changed", "p:new"]);
    let row = Row::new(DECL, "platform", cjin_evaluator::platform());
    let pass = save(&db, "p:pass", "pass", row.clone(), 20);
    let fail = save(&db, "p:fail", "fail", row, 20);
    save(&db, "p:changed", "pass", Row::new(WT, "Cargo.toml", "old"), 20);
    let value = fixture.run(&["proven"], 1);
    assert_eq!(value["inventory"], 4);
    assert_eq!(value["answered"], 2);
    assert_eq!(value["remaining"], 2);
    assert_eq!(value["ran"], 0);
    let rows = &value["tests"];
    assert_eq!(rows[0]["result_id"], pass);
    assert_eq!(rows[0]["outcome"], "pass");
    assert_eq!(rows[1]["result_id"], fail);
    assert_eq!(rows[1]["outcome"], "fail");
    assert_eq!(rows[2]["why"], json!(["Cargo.toml"]));
    assert_eq!(rows[3]["why"], json!(["new test"]));
    assert_eq!(value["findings"].as_array().unwrap().len(), 3);
    assert_eq!(fixture.run(&["prove", "--plan"], 0)["tests"], *rows);
}

#[test]
fn proven_passes_with_the_recorded_id_and_no_runs() {
    let fixture = Fixture::new();
    let db = fixture.listed(&["p:one"]);
    let id = save(&db, "p:one", "pass", Row::new(DECL, "platform", cjin_evaluator::platform()), 20);
    let result = fixture.run(&["proven"], 0);
    assert_eq!(result["ran"], 0);
    assert_eq!(result["answered"], 1);
    assert_eq!(result["tests"][0]["result_id"], id);
    assert_eq!(result["tests"][0]["why"], json!([]));
    assert_eq!(result["findings"], json!([]));
}

#[test]
fn environment_change_refuses_with_values_and_pending_reason() {
    let fixture = Fixture::new();
    let db = fixture.listed(&["p:one"]);
    save(&db, "p:one", "pass", Row::new(DECL, "platform", "previous"), 20);
    let result = fixture.run(&["prove"], 3);
    assert_eq!(result["remaining"], 1);
    assert_eq!(result["tests"][0]["why"], json!(["platform"]));
    assert_eq!(
        result["refusal"],
        format!(
            r#"platform changed from previous to {}; 1 units need a run. ccjin prove --tool-changed --because "<reason>""#,
            cjin_evaluator::platform()
        )
    );
}

#[cfg(unix)]
#[test]
fn live_batch_claim_is_a_refusal_with_the_owner_and_fix() {
    let fixture = Fixture::new();
    let db = fixture.listed(&[]);
    let pid = std::process::id();
    db.claim_batch("record", i64::from(pid), &|_| true).unwrap();
    let result = fixture.run(&["prove", "--record"], 3);
    assert_eq!(
        result["refusal"],
        format!("A batch run is already running (pid {pid}). Wait for it.")
    );
}
