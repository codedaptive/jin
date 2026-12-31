// codechi:test zit
mod support;

use cjin_store::SKIPPED;
use std::cell::{Cell, RefCell};
use support::{both, run};

#[test]
fn cleared_results_no_longer_answer_by_id() {
    let failures = RefCell::new(Vec::new());
    for case in ["forget", "replace with run", "replace pass with skip"] {
        let backend = Cell::new(0);
        both(|store| {
            let name = ["memory", "database"][backend.get()];
            backend.set(backend.get() + 1);
            let old = store.save_run(&run("k", "pass", &[]), &[]).unwrap();
            let kept = match case {
                "forget" => {
                    assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 1);
                    let kept = store.save_run(&run("other", "fail", &[]), &[]).unwrap();
                    kept
                }
                "replace with run" => store.save_runs_replacing(
                    &[run("k", "fail", &[])], "cargo", "crates/a", &[],
                    &[("a".into(), vec!["k".into()])], &[], &[],
                ).unwrap()[0].clone(),
                "replace pass with skip" => {
                    let kept = store.save_run(&run("k", "fail", &[]), &[]).unwrap();
                    let skip = store.save_runs_replacing(
                        &[run("k", SKIPPED, &[])], "cargo", "crates/a", &[],
                        &[("a".into(), vec!["k".into()])], &[], &[],
                    ).unwrap();
                    assert!(store.observation_of(&skip[0]).unwrap().is_some(), "{case} {name}: new skip");
                    kept
                }
                _ => unreachable!(),
            };
            let cleared_output = store.output_for(&old);
            let cleared_observation = store.observation_of(&old);
            let kept_output = store.output_for(&kept);
            let kept_observation = store.observation_of(&kept);
            if cleared_output != Ok(None) || cleared_observation != Ok(None)
                || kept_output != Ok(Some("log".into()))
                || !matches!(&kept_observation, Ok(Some(found)) if found.id == kept)
            {
                failures.borrow_mut().push(format!(
                    "{case} {name}: cleared output {cleared_output:?}, cleared observation {cleared_observation:?}, \
                     kept output {kept_output:?}, kept observation {kept_observation:?}"
                ));
            }
        });
    }
    assert_eq!(*failures.borrow(), Vec::<String>::new());
}
