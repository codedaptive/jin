//! second_run_due: whether a check's learning run is made once more at once (spec s8, the tracer paragraph).
use procio::{under_protected_folder, Unseen, UnseenWhy};
use receipts::Verdict;
use runners::cargo::cargo_compiled;

/// True when the first learning run of a check whose runner is `runner` is made a second time: the runner is
/// `cargo`, its output `log` holds cargo's `Compiling <name> v<version>` line (runners' `cargo_compiled`), its
/// `verdict` is not `hung`, `broken` or `not available`, and a program under /usr/bin, /bin, /sbin or /System was not
/// watched (`unseen` holds a `Protected` program `procio::under_protected_folder` names). Only macOS gives
/// `Protected`, so this is the spec's "on macOS". A first build links through the system's compiler there, which the
/// tracer cannot watch; a second run finds the build done and starts no such program.
pub(crate) fn second_run_due(runner: Option<&str>, log: &str, verdict: Verdict, unseen: &[Unseen]) -> bool {
    runner == Some("cargo")
        && !matches!(verdict, Verdict::Hung | Verdict::Broken | Verdict::NotAvailable)
        && unseen.iter().any(|u| u.why == UnseenWhy::Protected && under_protected_folder(&u.program))
        && cargo_compiled(log)
}
