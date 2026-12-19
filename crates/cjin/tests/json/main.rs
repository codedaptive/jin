// codechi:test rit
//! Check the command's entire stdout, including anything printed before or after the object.
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[path = "../support/cjin_under_test.rs"]
mod cjin_under_test;
mod fixture;
use fixture::Fixture;
mod forget;
mod read_only;
mod unusable_store;

fn fake_command(fixture: &Fixture) -> std::process::Command {
    use std::os::unix::fs::PermissionsExt;
    let fake = fixture.0.join("fake-ccting");
    std::fs::write(&fake, "#!/bin/sh\nexit 2\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut command = fixture.command();
    command.env("CJIN_CCTING", fake).env("CCTING_STATE_DIR", fixture.0.join("ting"));
    command
}

#[test]
fn plain_config_error_is_json_exit_four_for_prove_and_proven() {
    let fixture = Fixture::new();
    fixture.config("[");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "zut"], 4);
        assert!(value["refusal"].as_str().unwrap().contains("jin.toml"), "{verb}: {value}");
    }
}

#[test]
fn a_ting_answer_prove_cannot_use_is_the_no_ting_fault() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut']");
    let mut command = fake_command(&fixture);
    std::fs::write(fixture.0.join("fake-ccting"), "#!/bin/sh\ncase \"$1\" in\n --version) echo '1.0.1 (fixture)' ;;\n checkpoint) echo garbage; exit 1 ;;\n *) exit 2 ;;\nesac\n").unwrap();
    let out = command.args(["prove", "--level", "zut", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let refusal = value["refusal"].as_str().unwrap();
    assert!(refusal.contains("tool fault: no-ting;") && refusal.contains("Ting's answer cannot be used") && refusal.contains("slower path: ccting sync"), "{value}");
    assert_eq!(value["ran"], 0, "{value}");
}

#[test]
fn an_unlisted_level_is_an_unknown_level_fault_before_anything_runs() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut','zit']");
    for verb in ["prove", "proven"] {
        let out = fake_command(&fixture).args([verb, "--level", "top", "--json"]).output().unwrap();
        assert_eq!(out.status.code(), Some(4), "{verb}: {out:?}");
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let refusal = value["refusal"].as_str().unwrap();
        assert!(refusal.contains("tool fault: unknown-level;") && refusal.contains("slower path:") && refusal.contains("top is not one of the levels in jin.toml (levels: zut, zit)"), "{value}");
        assert_eq!(value["ran"], 0);
    }
}

#[test]
fn an_undeclared_zone_is_a_usage_fault() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']");
    for verb in ["prove", "proven"] {
        let out = fake_command(&fixture).args([verb, "--level", "zut", "--zone", "nowhere", "--json"]).output().unwrap();
        assert_eq!(out.status.code(), Some(4), "{verb}: {out:?}");
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let refusal = value["refusal"].as_str().unwrap();
        assert!(refusal.contains("tool fault: usage;") && refusal.contains("slower path:") && refusal.contains("jin.toml declares no zone nowhere"), "{value}");
    }
}
