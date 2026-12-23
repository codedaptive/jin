// codechi:test zut
use crate::prove::bound_cut::bound_cut;

#[test]
fn cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    let refused = "4:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (error, past, launched, saved, expected) in [
        (refused, true, 1, true, Err(refused)),
        (refused, true, 0, false, Err(refused)),
        (git, true, 0, false, Err("4:0 test runs were started, but no test result was saved before the bound passed.\ngit rev-parse: failed\ntool fault: no-progress; slower path: a longer --within, or none\ntool fault: git; slower path: the same command once git answers")),
        ("listing ended at the bound", true, 0, false, Err("4:0 test runs were started, but no test result was saved before the bound passed.\nlisting ended at the bound\ntool fault: no-progress; slower path: a longer --within, or none")),
        (git, false, 1, false, Err(git)),
        ("4:first\ntool fault: git; slower path: retry\nlast", true, 1, true, Ok("first\nlast")),
        (stop.as_str(), true, 1, false, Err("git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        (git, true, 1, false, Err("4:1 test run was started, but no test result was saved before the bound passed.\ngit rev-parse: failed\ntool fault: no-progress; slower path: a longer --within, or none\ntool fault: git; slower path: the same command once git answers")),
        (git, true, 2, false, Err("4:2 test runs were started, but no test result was saved before the bound passed.\ngit rev-parse: failed\ntool fault: no-progress; slower path: a longer --within, or none\ntool fault: git; slower path: the same command once git answers")),
        (git, true, 3, true, Ok("git rev-parse: failed")),
    ] {
        let result = bound_cut(error.into(), past, launched, saved);
        assert_eq!(result.as_deref().map_err(String::as_str), expected, "{error} past={past} launched={launched} saved={saved}");
    }
}
