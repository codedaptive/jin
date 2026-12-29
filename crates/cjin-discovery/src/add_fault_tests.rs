// codechi:test zut
use crate::Refused;
use std::time::Instant;

#[test]
fn add_fault_rows() {
    let fault = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", Instant::now());
    let cause = "pytest: collect: failed";
    let mut failures = Vec::new();
    for (name, inputs, reason, met, findings) in [
        ("met fault", vec![Some(fault.clone())], None, vec![fault.clone()], vec![]),
        ("tracer fault", vec![Some(fault.clone())], Some("trace unavailable"), vec![], vec![cause]),
        ("same cause twice", vec![Some(fault); 2], Some("trace unavailable"), vec![], vec![cause]),
        ("no fault", vec![None], Some("trace unavailable"), vec![], vec![]),
    ] {
        let mut refused = Refused::default();
        for input in inputs {
            refused.add_fault(input, reason);
        }
        if refused.met_faults != met || refused.findings != findings {
            failures.push(format!("{name}: refused={refused:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
