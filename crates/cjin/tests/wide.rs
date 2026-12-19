// codechi:test zit
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/fixture.rs"]
mod fixture;

use fixture::Fixture;
use serde_json::Value;

const REASON: &str = "Ting has no index of this folder: run ccting init";

#[test]
fn prove_text_names_wide_reason_before_and_after_the_run() {
    let fixture = Fixture::new();
    fixture.unready_ting();
    let out = fixture.command().args(["prove", "--level", "zut"]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    let wide = format!("full set, Ting not used: {REASON}");
    assert!(lines.iter().take(lines.len().saturating_sub(1)).any(|line| line.contains(&wide)), "{text}");
    assert!(lines.last().is_some_and(|line| line.contains(&wide)), "{text}");
}

#[test]
fn prove_json_names_wide_reason() {
    let fixture = Fixture::new();
    fixture.unready_ting();
    let out = fixture.command().args(["prove", "--level", "zut", "--json"]).output().unwrap();
    let report: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(report["wide"], REASON, "{report}");
}
