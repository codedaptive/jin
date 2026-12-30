// codechi:test zut
use crate::Refused;
use std::time::Instant;

#[test]
fn add_fault_rows() {
    let fault = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", Instant::now());
    let cause = "pytest: collect: failed";
    let (temp_fault, temp_cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"),
    );
    let temp = cjin_runner::MetFault { fault: temp_fault, cause: temp_cause, met: fault.met };
    let later = fault.met + std::time::Duration::from_secs(1);
    let wait = cjin_runner::MetFault::new("pytest", "list", "wait failed", "wait-error", fault.met);
    let repeat = cjin_runner::MetFault::new("pytest", "list", "later failure", "wait-error", later);
    let repeat_tool = cjin_runner::MetFault::new("pytest", "run", "different failure", "tool-missing", later);
    let other_tool = cjin_runner::MetFault::new("cargo", "build", "failed", "tool-missing", fault.met + std::time::Duration::from_millis(1));
    let mut refused = Refused::default();
    refused.add_fault([repeat, fault.clone(), temp.clone(), wait.clone()], Some(cause));
    assert_eq!(refused.met_faults, [temp.clone(), wait]);
    assert_eq!(refused.findings, [cause]);
    let mut failures = Vec::new();
    for (name, inputs, reason, met, findings) in [
        ("no temp folder beside a tracer reason", vec![temp.clone()], Some("trace unavailable"), vec![temp], vec![]),
        ("met fault", vec![fault.clone()], None, vec![fault.clone()], vec![]),
        ("tracer fault", vec![fault.clone()], Some(cause), vec![], vec![cause]),
        ("same cause twice", vec![fault.clone(); 2], Some(cause), vec![], vec![cause]),
        ("same reason per tool", vec![repeat_tool, other_tool.clone(), fault.clone()], None,
            vec![fault, other_tool], vec![]),
        ("no fault", vec![], Some("trace unavailable"), vec![], vec![]),
    ] {
        let mut refused = Refused::default();
        refused.add_fault(inputs, reason);
        if refused.met_faults != met || refused.findings != findings {
            failures.push(format!("{name}: refused={refused:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
