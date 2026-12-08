use super::support::{check, script, TempDir};
use checks::Kind;
use receipts::{Here, Mismatch, Receipt};
use std::fs;

#[test]
fn unreadable_cargo_never_matches_a_receipt() {
    let dir = TempDir::new();
    for (folder, output) in [("good", "echo 'cargo 1.82.0 (abc 2024-10-15)'"), ("bad", "exit 1")] {
        fs::create_dir(dir.outside(folder)).unwrap();
        script(&dir.outside(folder).join("cargo"), output, "");
    }
    let rustc = script(&dir.outside("rustc"), "echo 'rustc 1.82.0 (abc 2024-10-15)'", "");
    let mut check = check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    check.env.insert("RUSTC".into(), rustc.to_str().unwrap().into());
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let mut failures = Vec::new();
    for (label, recorded, current) in [
        ("recorded cargo, probe fails now", "good", "bad"),
        ("made while cargo failed, still fails", "bad", "bad"),
        ("made while cargo failed, cargo reads now", "bad", "good"),
    ] {
        let mut versions = |folder: &str| {
            let path = std::env::join_paths(
                std::iter::once(dir.outside(folder)).chain(std::env::split_paths(&inherited)),
            ).unwrap();
            check.env.insert("PATH".into(), path.to_str().unwrap().into());
            runners::tool_versions(&check, &dir.path(""))
        };
        let receipt = Receipt {
            platform: receipts::current_platform(),
            tools: versions(recorded),
            ..Default::default()
        };
        let here = Here { platform: receipts::current_platform(), tools: versions(current) };
        let mismatch = receipts::mismatch_of(&receipt, &here);
        if !matches!(&mismatch, Some(Mismatch::Tool { name, .. }) if name == "cargo") {
            failures.push(format!("{label}: expected cargo mismatch, got {mismatch:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
