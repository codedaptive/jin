use crate::directory::test_receipt;
use crate::receipt::{Receipt, RunScope, StoredReceipt, Verdict};

use super::{kept_as_shared, test_reach_receipt};

fn stored(receipt: Receipt, scope: RunScope) -> StoredReceipt {
    StoredReceipt { receipt, scope, in_directory: false }
}

#[test]
fn kept_as_shared_is_a_whole_or_reach_scope_of_the_receipts_own_kind_that_is_not_not_available() {
    let (proven, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (failed, _) = test_receipt("unit", "linux-x86_64", 2, Verdict::Failed, &["a"]);
    let (not_available, _) = test_receipt("unit", "linux-x86_64", 3, Verdict::NotAvailable, &["a"]);
    let reach = test_reach_receipt(&proven, "b45e").receipt;
    let mut only = proven.receipt.clone();
    only.selection = "only".into();
    let rows = [
        ("whole run of a whole receipt, proven", stored(proven.receipt.clone(), RunScope::Whole), true),
        ("whole run of a whole receipt, failed verdict", stored(failed.receipt.clone(), RunScope::Whole), true),
        ("failed scope", stored(proven.receipt.clone(), RunScope::Failed), false),
        ("only scope of an only receipt", stored(only, RunScope::Only), false),
        ("whole scope of a reach receipt", stored(reach.clone(), RunScope::Whole), false),
        ("reach scope of a reach receipt", stored(reach, RunScope::Reach), true),
        ("reach scope of a whole receipt", stored(proven.receipt.clone(), RunScope::Reach), false),
        ("not available", stored(not_available.receipt, RunScope::Whole), false),
    ];
    for (case, stored, expected) in rows {
        assert_eq!(kept_as_shared(&stored), expected, "{case}");
    }
}
