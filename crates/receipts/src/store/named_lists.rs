use std::collections::BTreeSet;

use crate::directory::test_list_name;
use crate::receipt::Receipt;

/// The file names (`tests-<hash>.txt`) of the lists `receipts` name: each receipt's list, its earlier list when it
/// has one, and, for a reach receipt, the lists its carried base receipt names in turn. A carried base that does not
/// read as a receipt names no list.
pub(super) fn named_lists<'a>(receipts: impl IntoIterator<Item = &'a Receipt>) -> BTreeSet<String> {
    let mut named = BTreeSet::new();
    for receipt in receipts {
        add_named_lists(receipt, &mut named);
    }
    named
}

fn add_named_lists(receipt: &Receipt, named: &mut BTreeSet<String>) {
    named.insert(test_list_name(&receipt.tests.list));
    if let Some(earlier) = &receipt.tests.earlier_list {
        named.insert(test_list_name(earlier));
    }
    if let Some(base) = receipt
        .reach
        .as_ref()
        .and_then(|reach| serde_json::from_value::<Receipt>(reach.base_receipt.clone()).ok())
    {
        add_named_lists(&base, named);
    }
}
