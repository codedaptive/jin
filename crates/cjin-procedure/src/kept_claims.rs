use cjin_rows::{Row, CLAIM, NODE, WT};
use std::borrow::Cow;
use std::collections::BTreeSet;

pub(crate) fn kept_claims<'a>(claims: &'a [Row], rows: &[Row], kept: &BTreeSet<Row>) -> Cow<'a, [Row]> {
    if kept.is_empty() {
        return Cow::Borrowed(claims);
    }
    let answered: BTreeSet<_> = rows.iter().filter(|r| kept.contains(r)).filter_map(|r| {
        match r.kind.as_str() {
            WT | CLAIM => Some((CLAIM, r.name.as_str())),
            NODE => Some((NODE, r.name.as_str())),
            _ => None,
        }
    }).collect();
    let required = |claim: &Row| !answered.contains(&(claim.kind.as_str(), claim.name.as_str()));
    if claims.iter().all(required) {
        return Cow::Borrowed(claims);
    }
    Cow::Owned(claims.iter().filter(|claim| required(claim)).cloned().collect())
}

#[cfg(test)]
#[path = "kept_claims_tests.rs"]
mod kept_claims_tests;
