use serde_json::json;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::RunOutput;

fn output() -> RunOutput {
    let (sealed, test_names) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a", "t::b"]);
    RunOutput { sealed, test_names, scope: RunScope::Whole, log: b"ok\n".to_vec(), results: json!({"passed": 2}) }
}

#[test]
fn an_output_holds_what_it_was_given() {
    let out = output();
    assert_eq!(out.sealed.receipt.check.id, "unit");
    assert_eq!(out.test_names, vec!["t::a".to_owned(), "t::b".to_owned()]);
    assert_eq!(out.scope, RunScope::Whole);
    assert_eq!(out.log, b"ok\n".to_vec());
    assert_eq!(out.results, json!({"passed": 2}));
}

#[test]
fn outputs_differing_in_one_field_differ() {
    let base = output();
    assert_ne!(base, RunOutput { scope: RunScope::Failed, ..output() });
    assert_ne!(base, RunOutput { test_names: vec!["t::a".into()], ..output() });
    assert_ne!(base, RunOutput { log: b"other\n".to_vec(), ..output() });
    assert_ne!(base, RunOutput { results: json!({"passed": 1}), ..output() });
    let (other, _) = test_receipt("unit", "linux-x86_64", 20, Verdict::Failed, &["t::a", "t::b"]);
    assert_ne!(base, RunOutput { sealed: other, ..output() });
}

#[test]
fn a_cloned_output_equals_the_original() {
    let out = output();
    assert_eq!(out.clone(), out);
}
