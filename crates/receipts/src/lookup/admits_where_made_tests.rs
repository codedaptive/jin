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

/// A receipt on `platform` with `cargo` 1.80, made under `MODEL_DIR` set to another value than the rows ask for,
/// sealed and signed by `build-one`.
fn with_other_caller_env(platform: &str) -> Receipt {
    let mut receipt = fixture_receipt("t1", platform, 10, Verdict::Proven);
    receipt.tools = BTreeMap::from([("cargo".into(), "1.80".into())]);
    receipt.code.caller_env = BTreeMap::from([("MODEL_DIR".into(), Some("e3b0c44298fc1c14".into()))]);
    seal_receipt_built(receipt, "build-one").receipt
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
    let model_dir = BTreeMap::from([("MODEL_DIR".into(), Some("ba7816bf8f01cfea".into()))]);
    let here_caller_env = Narrowing { caller_env: Some(model_dir), ..here.clone() };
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
        ("caller_env: this platform, other values", with_other_caller_env("linux-x86_64"), here_caller_env.clone(),
            false),
        ("caller_env: another platform is judged as recorded", with_other_caller_env("macos-arm64"), here_caller_env,
            true),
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
