//! `module_absent`: a go line saying an imported package's module does not exist, the code's own fault.
//!
//! No sibling unit tests: `go_verdict_tests.rs` proves a run holding one is `failed`, not `broken`, unless the
//! lookup after its module error is in the checksum database, which `go_broken` reads as broken.

/// Whether `line` says go found no module for an imported package because none exists or the repository's own
/// build list or vendor folder lacks it, ignoring case: it holds "cannot find module providing package" and the
/// source's answer that the module is not there (`404 Not Found`, `410 Gone`) or that `-mod=readonly` or
/// `-mod=vendor` kept go to the repository's own modules. Then the code asks for what it does not declare.
pub(crate) fn module_absent(line: &str) -> bool {
    const ABSENT: &[&str] = &[
        ": 404 not found",
        ": 410 gone",
        "import lookup disabled by -mod=readonly",
        "import lookup disabled by -mod=vendor",
    ];
    let lower = line.to_lowercase();
    lower.contains("cannot find module providing package") && ABSENT.iter().any(|answer| lower.contains(answer))
}
