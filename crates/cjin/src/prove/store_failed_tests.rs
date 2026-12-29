// codechi:test zut
use super::store_failed;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended}};

#[test]
fn recovers_store_errors_before_and_after_launch() {
    let busy = "4:store not ready, nothing run: busy\ntool fault: store-not-ready; slower path: retry";
    let lost = "4:Stopped. What finished is not kept.\nstore not ready, results not kept: busy\ntool fault: store-not-ready; slower path: retry";
    for (error, kept, launched, stopped, listings, expected) in [
        (Failed("4:git failed".into()), None, 0, 0, 2, None),
        (Failed("4:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()), None, 2, 1, 1, None),
        (Stopped(Bound, busy.into()), None, 0, 0, 2, None),
        (Stopped(Ended, lost.into()), Some(false), 4, 3, 2, Some((4, 3, 2, "Stopped. What finished is not kept.\nstore not ready, results not kept: busy"))),
        (Stopped(Bound, lost.into()), Some(false), 4, 3, 2, Some((4, 3, 2, "Stopped. What finished is not kept.\nstore not ready, results not kept: busy"))),
        (Failed(busy.into()), None, 0, 0, 2, Some((0, 0, 2, "store not ready, nothing run: busy"))),
        (Failed(lost.into()), Some(false), 4, 3, 2, Some((4, 3, 2, "Stopped. What finished is not kept.\nstore not ready, results not kept: busy"))),
        (Failed("4:Stopped. What finished is not kept.\nstore not ready, results not kept: busy".into()), Some(false), 4, 3, 2, Some((4, 3, 2, "Stopped. What finished is not kept."))),
        (Stopped(Ended, lost.into()), None, 4, 3, 2, None),
        (Stopped(Bound, lost.into()), Some(true), 4, 3, 2, None),
    ] {
        let result = store_failed(&error, launched, stopped, listings, kept);
        assert_eq!(result.as_ref().map(|(p, cause)| (p.launched, p.stopped, p.listings_saved, cause.as_str())), expected, "{error:?} {kept:?}");
    }
    for error in [
        "4:git failed\ntool fault: git; slower path: g\nstore not ready, results not kept: busy\ntool fault: store-not-ready; slower path: p",
        "4:store not ready, results not kept: busy\ntool fault: store-not-ready; slower path: p\ngit failed\ntool fault: git; slower path: g",
    ] {
        assert!(store_failed(&Failed(error.into()), 0, 0, 0, Some(false)).is_some(), "{error}");
    }
}
