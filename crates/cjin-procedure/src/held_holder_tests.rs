// codechi:test zut
use super::held_holder::held_holder;
use crate::{Declared, Known};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn held_holder_holds_only_a_holder_that_declares_no_level_its_place_runs() {
    let holder = "a/tests/suite/main.rs";
    let root = || vec![("repo".to_string(), "rit".to_string())];
    let zone = || vec![("zone:a".to_string(), "zit".to_string())];
    let mut failures = Vec::new();
    for (name, in_declared, listed, own, runs, kept, held_after, declare_at) in [
        ("declared rit, missing from declared", false, Known::Test, Declared::Listed("rit".into()), root(), true, false, Some("rit")),
        ("declared zit in a zone", false, Known::Test, Declared::Listed("zit".into()), zone(), true, false, Some("zit")),
        ("declared zit in no zone", false, Known::Test, Declared::Listed("zit".into()), root(), true, true, None),
        ("declares no level", false, Known::Test, Declared::Undeclared, root(), true, true, None),
        ("declares an unlisted level", false, Known::Test, Declared::Unlisted("unit".into()), root(), true, true, None),
        ("in declared", true, Known::Test, Declared::Listed("zut".into()), zone(), true, false, None),
        ("a product file", false, Known::Product, Declared::Listed("rit".into()), root(), false, false, None),
    ] {
        let declared: BTreeMap<String, String> =
            if in_declared { [(holder.to_string(), "zut".to_string())].into() } else { BTreeMap::new() };
        let mut held = BTreeSet::new();
        let (got, at) = held_holder(Some(holder.into()), &declared, |_| listed, &own, &runs, &mut held);
        let want_held: BTreeSet<String> = if held_after { [holder.to_string()].into() } else { BTreeSet::new() };
        if got.is_some() != kept || held != want_held || at.as_deref() != declare_at {
            failures.push(format!("{name}: kept {got:?}, held {held:?}, declared at {at:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
