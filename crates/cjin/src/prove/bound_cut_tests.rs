// codechi:test zut
use crate::prove::bound_cut::bound_cut;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn cut_at_deadline() {
    let stop = "git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    let refused = "4:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let bound = "Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let full = "4:b listing was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: [limits] build = \"7m\" in jin.toml";
    let bound_fault = "4:Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: git; slower path: the same command once git answers";
    let missing = "4:cargo: cargo test: executable not found\ntool fault: tool-missing; slower path: cargo installed, then the same command";
    let build = "1:build failed: was stopped at the bound --within gave this invocation";
    let ting = "Ting was stopped at the call's --within bound; the same command asks again";
    let not_ready = "Ting is not ready: Ting was stopped at the call's --within bound; the same command asks again";
    for (error, launched, saved, expected) in [
        (Failed(refused.into()), 1, true, Err(Failed(refused.into()))),
        (Failed(refused.into()), 0, false, Err(Failed(refused.into()))),
        (Failed(git.into()), 0, false, Err(Failed(git.into()))),
        (Failed(git.into()), 3, true, Err(Failed(git.into()))),
        (Failed(full.into()), 1, true, Err(Failed(full.into()))),
        (Failed(full.into()), 0, false, Err(Failed(full.into()))),
        (Stopped(Bound, bound.into()), 0, true, Ok(bound)),
        (Stopped(Bound, bound.into()), 1, true, Ok(bound)),
        (Stopped(Bound, bound.into()), 0, false, Err(Failed("4:0 test runs started, and neither a finished test nor the whole listing of a root was saved.\nListing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none".into()))),
        (Stopped(Bound, bound.into()), 1, false, Err(Failed("4:1 test runs started, and neither a finished test nor the whole listing of a root was saved.\nListing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none".into()))),
        (Stopped(Bound, bound.into()), 2, false, Err(Failed("4:2 test runs started, and neither a finished test nor the whole listing of a root was saved.\nListing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none".into()))),
        (Stopped(Bound, ting.into()), 0, true, Ok(ting)),
        (Stopped(Bound, ting.into()), 0, false, Err(Failed("4:0 test runs started, and neither a finished test nor the whole listing of a root was saved.\nTing was stopped at the call's --within bound; the same command asks again\ntool fault: no-progress; slower path: a longer --within, or none".into()))),
        (Stopped(Bound, not_ready.into()), 1, true, Ok(not_ready)),
        (Stopped(Bound, not_ready.into()), 1, false, Err(Failed("4:1 test runs started, and neither a finished test nor the whole listing of a root was saved.\nTing is not ready: Ting was stopped at the call's --within bound; the same command asks again\ntool fault: no-progress; slower path: a longer --within, or none".into()))),
        (Failed(build.into()), 0, false, Err(Failed(build.into()))),
        (Failed(build.into()), 1, true, Err(Failed(build.into()))),
        (Stopped(Bound, bound_fault.into()), 1, true, Err(Stopped(Bound, bound_fault.into()))),
        (Failed(missing.into()), 0, false, Err(Failed(missing.into()))),
        (Stopped(Ended, stop.into()), 1, false, Err(Stopped(Ended, stop.into()))),
        (Failed(bound.into()), 1, true, Err(Failed(bound.into()))),
        (Stopped(Refused, bound.into()), 0, false, Err(Stopped(Refused, bound.into()))),
        (Stopped(Bound, "4:cut".into()), 1, true, Ok("cut")),
        (Stopped(Bound, "4:cut\ntool fault: git; slower path: retry".into()), 1, false,
            Err(Failed("4:1 test runs started, and neither a finished test nor the whole listing of a root was saved.\ncut\ntool fault: no-progress; slower path: a longer --within, or none\ntool fault: git; slower path: retry".into()))),
    ] {
        let result = bound_cut(error.clone(), launched, saved);
        assert_eq!(result.as_ref().map(String::as_str), expected.as_ref().copied(), "{error:?} launched={launched} saved={saved}");
    }
}
