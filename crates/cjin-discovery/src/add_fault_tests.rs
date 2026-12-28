// codechi:test zut
use crate::Refused;
use std::time::Instant;

#[test]
fn add_fault_rows() {
    let fault = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", Instant::now());
    let cause = "pytest: collect: failed";
    let mut failures = Vec::new();
    for (name, inputs, tracer, met, findings) in [
        ("met fault", vec![Some(fault.clone())], false, vec![fault.clone()], vec![]),
        ("tracer fault", vec![Some(fault.clone())], true, vec![], vec![cause]),
        ("same cause twice", vec![Some(fault); 2], true, vec![], vec![cause]),
        ("no fault", vec![None], true, vec![], vec![]),
    ] {
        let mut refused = Refused::default();
        for input in inputs {
            refused.add_fault(input, tracer);
        }
        if refused.met_faults != met || refused.findings != findings {
            failures.push(format!("{name}: refused={refused:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
