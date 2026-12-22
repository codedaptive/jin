use cjin_store::Receipt;
use std::collections::BTreeSet;

pub(super) fn remove_standing_on(receipts: &mut Vec<(String, Receipt)>, tests: &[&str]) -> BTreeSet<String> {
    let mut doomed: BTreeSet<String> =
        receipts.iter().filter(|(_, r)| r.tests.iter().any(|t| tests.contains(&t.test.as_str()))).map(|(id, _)| id.clone()).collect();
    loop {
        let above: Vec<String> = receipts.iter()
            .filter(|(id, r)| !doomed.contains(id) && r.children.iter().any(|c| doomed.contains(c)))
            .map(|(id, _)| id.clone()).collect();
        if above.is_empty() {
            break;
        }
        doomed.extend(above);
    }
    receipts.retain(|(id, _)| !doomed.contains(id));
    doomed
}

#[cfg(test)]
#[path = "remove_standing_on_tests.rs"]
mod tests;
