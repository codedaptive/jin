// codechi:test zut
use crate::failed_fault::failed_fault;
use cjin_cases::ToolFault;

#[test]
fn failed_fault_keeps_marked_fallback_and_encoded_causes() {
    let rows = [
        (
            "marked without cause",
            "ting:Ting has no index of /r",
            ToolFault::new("ting-not-ready", "The same command once Ting is ready"),
            Some("Ting not ready, nothing run: Ting has no index of /r"),
        ),
        (
            "unmarked with exit prefix",
            "4:boom",
            ToolFault::new("internal", "the tests run by their own tool, without Jin"),
            Some("boom"),
        ),
        (
            "unmarked without exit prefix",
            "boom",
            ToolFault::new("internal", "the tests run by their own tool, without Jin"),
            Some("boom"),
        ),
        (
            "marked with cause",
            "ting:gone\ntool fault: git; slower path: retry",
            ToolFault::new("git", "retry"),
            Some("gone"),
        ),
        (
            "unmarked with cause",
            "4:gone\ntool fault: git; slower path: retry",
            ToolFault::new("git", "retry"),
            Some("gone"),
        ),
    ];
    let failures: Vec<_> = rows.into_iter().filter_map(|(label, input, fault, cause)| {
        let expected = (fault, cause.map(str::to_owned));
        let actual = failed_fault(input);
        (actual != expected).then(|| format!("{label}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
