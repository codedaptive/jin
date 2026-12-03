use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::{seal_receipt_built, OutsideEntry, OutsideState, Receipt, Verdict};

use super::{admits_where_made, fixture_receipt, Narrowing};

/// A receipt on `platform` with `cargo` at `version`, sealed and signed by `build`.
fn with_cargo(platform: &str, version: &str, build: &str) -> Receipt {
    let mut receipt = fixture_receipt("t1", platform, 10, Verdict::Proven);
    receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
    seal_receipt_built(receipt, build).receipt
}

#[test]
fn admits_where_made_judges_another_platform_as_recorded() {
    let here = Narrowing {
        here: Some(Here { platform: "linux-x86_64".into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) }),
        build: Some("build-one".into()),
        ..Default::default()
    };
    // Asks for an outside state the receipts (recorded with none) were not made under.
    let lab = vec![OutsideEntry { entry: "../lab".into(), state: OutsideState::Absent }];
    let here_outside = Narrowing { outside: Some(lab), ..here.clone() };
    // Each row: case, receipt, narrowing, admitted.
    let rows = [
        ("here: this platform, tools match", with_cargo("linux-x86_64", "1.80", "build-one"), here.clone(), true),
        ("here: this platform, a tool differs", with_cargo("linux-x86_64", "1.79", "build-one"), here.clone(), false),
        ("here: another platform with other tools, signed build-one", with_cargo("macos-arm64", "1.79", "build-one"),
            here.clone(), true),
        ("here: another platform of another build", with_cargo("macos-arm64", "1.80", "build-two"), here.clone(), true),
        ("here: another platform unsigned", fixture_receipt("t1", "macos-arm64", 10, Verdict::Proven), here, false),
        ("outside: this platform, another outside state", with_cargo("linux-x86_64", "1.80", "build-one"),
            here_outside.clone(), false),
        ("outside: another platform is judged as recorded", with_cargo("macos-arm64", "1.80", "build-one"),
            here_outside, true),
        ("here None: another platform with other tools", with_cargo("macos-arm64", "1.79", "build-one"),
            Narrowing::default(), true),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter(|(_, receipt, narrowing, admitted)| admits_where_made(receipt, narrowing) != *admitted)
        .map(|(case, ..)| case)
        .collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
