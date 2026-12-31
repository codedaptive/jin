// codechi:test zut
use super::UnusableStore;
use cjin_store::*;

#[test]
fn every_method_reports_the_open_error() {
    let reason = "the database x has schema 9, newer than this program's 8; install the newer program";
    let db = UnusableStore(reason.into());
    let receipt = Receipt {
        node: "node".into(), level: "zut".into(), code: "code".into(), files: Default::default(),
        outside: Default::default(), tests: vec![], children: vec![], complete: true,
    };
    let run = SavedRun {
        test: "test", key: "key", rows: &[], duration_ms: 1, platform: "platform", outcome: "pass",
        output: "", caller: "caller", group: None,
    };
    let call = Invocation {
        caller: "caller", kind: "prove", reason: "", picked: 1, answered: 0, ran: 1, refused: 0, seconds: 1,
    };
    for (method, error) in [
        ("save_receipt", db.save_receipt(&receipt).err()),
        ("receipt", db.receipt("id").err()),
        ("receipt_for", db.receipt_for("node", "zut", "code").err()),
        ("latest_receipt", db.latest_receipt("node", "zut").err()),
        ("latest_states", db.latest_states("node", "zut").err()),
        ("save_receipt_with_caller_env", db.save_receipt_with_caller_env(&receipt, &CallerEnv::new()).err()),
        ("caller_env_of_receipt", db.caller_env_of_receipt("id").err()),
        ("save_receipt_with_config", db.save_receipt_with_config(&receipt, &CallerEnv::new(), "cfg").err()),
        ("config_digest_of_receipt", db.config_digest_of_receipt("id").err()),
        ("programs", db.programs("test").err()),
        ("learn_program", db.learn_program("test", "program").err()),
        ("build_reads", db.build_reads("unit", "artifact").err()),
        ("save_build_reads", db.save_build_reads("unit", "artifact", &[]).err()),
        ("observations_of", db.observations_of(&[]).err()),
        ("observation_of", db.observation_of("id").err()),
        ("unsettled_among", db.unsettled_among(&[]).err()),
        ("output_for", db.output_for("id").err()),
        ("save_runs", db.save_runs(&[]).err()),
        ("save_runs_made_with", db.save_runs_made_with(&[], "runner", &[]).err()),
        ("save_run", db.save_run(&run).err()),
        ("forget_test", db.forget_test("test", &[]).err()),
        ("save_runs_replacing", db.save_runs_replacing(&[], &[], &[]).err()),
        ("forget_passes", db.forget_passes(&[]).err()),
        ("registrations_of", db.registrations_of(&[]).err()),
        ("latest_keys", db.latest_keys(&[]).err()),
        ("rows_of", db.rows_of("test", "key").err()),
        ("groups_of", db.groups_of(&[]).err()),
        ("tests_for_paths", db.tests_for_paths("file", None).err()),
        ("readers", db.readers("kind", "file").err()),
        ("built_from", db.built_from("kind", "file", None).err()),
        ("inventories_of", db.inventories_of("source").err()),
        ("save_inventory", db.save_inventory("source", "key", &[], &[], &[]).err()),
        ("save_inventory_needing", db.save_inventory_needing("source", "key", &[], &[], &[], None).err()),
        ("pending_of", db.pending_of(&[]).err()),
        ("save_pending", db.save_pending("test", "why", &[]).err()),
        ("clear_pending", db.clear_pending(&[]).err()),
        ("update_faults", db.update_faults(&[], &Faults::new()).err()),
        ("save_findings", db.save_findings(&[]).err()),
        ("save_feedback", db.save_feedback("kind", &[], "message").err()),
        ("save_finding", db.save_finding("kind", "test", &[], "message").err()),
        ("save_invocation", db.save_invocation(&call).err()),
        ("findings", db.findings().err()),
        ("start_call", db.start_call(1, 0).err()),
        ("close_call", db.close_call(1, None).err()),
        ("prune", db.prune(&Prune { versions: vec![], live: None }).err()),
        ("prune_after_stop", db.prune_after_stop(&Prune { versions: vec![], live: None }).err()),
        ("prune_all", db.prune_all(&Prune { versions: vec![], live: None }).err()),
        ("unclosed_calls", db.unclosed_calls().err()),
    ] {
        let err = error.expect(method);
        assert_eq!(Unusable::of(&err).map(|problem| problem.reason), Some(reason.to_string()), "{method}");
    }
}
