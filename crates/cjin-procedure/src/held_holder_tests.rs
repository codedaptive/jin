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
    for (name, in_declared, listed, own, runs, kept, held_after) in [
        ("declared rit, missing from declared", false, Known::Test, Declared::Listed("rit".into()), root(), true, false),
        ("declared zit in a zone", false, Known::Test, Declared::Listed("zit".into()), zone(), true, false),
        ("declared zit in no zone", false, Known::Test, Declared::Listed("zit".into()), root(), true, true),
        ("declares no level", false, Known::Test, Declared::Undeclared, root(), true, true),
        ("declares an unlisted level", false, Known::Test, Declared::Unlisted("unit".into()), root(), true, true),
        ("in declared", true, Known::Test, Declared::Listed("zut".into()), zone(), true, false),
        ("a product file", false, Known::Product, Declared::Undeclared, root(), false, false),
    ] {
        let declared: BTreeMap<String, String> =
            if in_declared { [(holder.to_string(), "zut".to_string())].into() } else { BTreeMap::new() };
        let mut held = BTreeSet::new();
        let got = held_holder(Some(holder.into()), &declared, |_| listed, &own, &runs, &mut held);
        let want_held: BTreeSet<String> = if held_after { [holder.to_string()].into() } else { BTreeSet::new() };
        if got.is_some() != kept || held != want_held {
            failures.push(format!("{name}: kept {got:?}, held {held:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
