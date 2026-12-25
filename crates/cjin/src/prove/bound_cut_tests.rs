// codechi:test zut
use crate::prove::bound_cut::bound_cut;

#[test]
fn cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    let refused = "4:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let bound = "Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let full = "4:b listing was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: [limits] build = \"7m\" in jin.toml";
    let bound_fault = "4:Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: git; slower path: the same command once git answers";
    let missing = "4:cargo: cargo test: executable not found\ntool fault: tool-missing; slower path: cargo installed, then the same command";
    for (error, launched, saved, expected) in [
        (refused, 1, true, Err(refused)),
        (refused, 0, false, Err(refused)),
        (git, 0, false, Err(git)),
        (git, 3, true, Err(git)),
        (full, 1, true, Err(full)),
        (full, 0, false, Err(full)),
        (bound, 0, true, Ok(bound)),
        (bound, 1, true, Ok(bound)),
        (bound, 0, false, Err("4:0 test runs started, and neither a finished test nor the whole listing of a root was saved.\nListing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none")),
        (bound, 1, false, Err("4:1 test runs started, and neither a finished test nor the whole listing of a root was saved.\nListing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none")),
        (bound, 2, false, Err("4:2 test runs started, and neither a finished test nor the whole listing of a root was saved.\nListing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none")),
        ("Ting was stopped at the call's --within bound; the same command asks again", 0, true, Ok("Ting was stopped at the call's --within bound; the same command asks again")),
        ("Ting was stopped at the call's --within bound; the same command asks again", 0, false, Err("4:0 test runs started, and neither a finished test nor the whole listing of a root was saved.\nTing was stopped at the call's --within bound; the same command asks again\ntool fault: no-progress; slower path: a longer --within, or none")),
        ("Ting is not ready: Ting was stopped at the call's --within bound; the same command asks again", 1, true, Ok("Ting is not ready: Ting was stopped at the call's --within bound; the same command asks again")),
        ("Ting is not ready: Ting was stopped at the call's --within bound; the same command asks again", 1, false, Err("4:1 test runs started, and neither a finished test nor the whole listing of a root was saved.\nTing is not ready: Ting was stopped at the call's --within bound; the same command asks again\ntool fault: no-progress; slower path: a longer --within, or none")),
        ("1:build failed: was stopped at the bound --within gave this invocation", 0, false, Err("1:build failed: was stopped at the bound --within gave this invocation")),
        ("1:build failed: was stopped at the bound --within gave this invocation", 1, true, Err("1:build failed: was stopped at the bound --within gave this invocation")),
        (bound_fault, 1, true, Err(bound_fault)),
        (missing, 0, false, Err(missing)),
        (stop.as_str(), 1, false, Err("git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
    ] {
        let result = bound_cut(error.into(), launched, saved);
        assert_eq!(result.as_deref().map_err(String::as_str), expected, "{error} launched={launched} saved={saved}");
    }
}
