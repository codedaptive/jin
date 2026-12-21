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
mod show;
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

#[cfg(unix)]
#[test]
fn prove_json_with_nothing_to_run_is_one_document() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let fixture = Fixture::new();
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path())
        .args(["init", "-q", "-b", "main"]).status().unwrap().success());
    std::fs::write(repo.path().join("jin.toml"), "levels = ['zut']\n").unwrap();
    std::fs::write(repo.path().join("file.txt"), "one file\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path())
        .args(["add", "jin.toml", "file.txt"]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    let fake = fixture.0.join("fake-ccting-ready");
    std::fs::write(&fake, r#"#!/bin/sh
case "$1" in
  status) echo '{"initialized":true,"version":"1.1.4","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  checkpoint) echo '{"fresh":true,"pending":0}' ;;
  --version) echo "1.1.4 (fixture)" ;;
  tests) echo '{"tests":[]}' ;;
  *) exit 2 ;;
esac
"#).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .env("CJIN_CCTING", fake).args(["prove", "--level", "zut", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stdout = out.stdout.strip_suffix(b"\n").unwrap();
    let value: serde_json::Value = serde_json::from_slice(stdout).unwrap();
    assert_eq!(value["exit"], 0);
    assert_eq!(value["ran"], 0);
    assert_eq!(value["tests"], serde_json::json!([]));
    assert!(value["size"].as_str().unwrap().starts_with("size: this proof runs no test."), "{value}");
    assert!(value["fault"].is_null(), "{value}");
}

#[cfg(unix)]
#[test]
fn prove_json_with_ting_not_read_in_time_is_one_document() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let fixture = Fixture::new();
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path())
        .args(["init", "-q", "-b", "main"]).status().unwrap().success());
    std::fs::create_dir(repo.path().join("z")).unwrap();
    std::fs::write(repo.path().join("jin.toml"),
        "levels = [\"zut\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    let test_file = repo.path().join("z/test_a.py");
    std::fs::write(&test_file, "def test_a():\n    assert 1 == 1\n\ndef test_b():\n    assert 2 == 2\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path())
        .args(["add", "jin.toml", "z/test_a.py"]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    std::fs::write(&test_file, "def test_a():\n    assert 3 == 3\n\ndef test_b():\n    assert 2 == 2\n").unwrap();

    let bin = fixture.0.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let ting = bin.join("ccting");
    std::fs::write(&ting, concat!(
        "#!/bin/sh\n",
        "if [ \"$1\" = status ]; then\n",
        "  printf '%s\\n' '{\"initialized\":true,\"version\":\"1.1.4\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":false},\"notReadInTime\":[\"filesNeedingReindex\"]}'\n",
        "  exit 0\nfi\nexit 2\n"
    )).unwrap();
    std::fs::set_permissions(&ting, std::fs::Permissions::from_mode(0o700)).unwrap();
    let path = std::env::join_paths(std::iter::once(bin).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap())
    )).unwrap();

    for call in 1..=2 {
        let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
            .env_remove("CJIN_CCTING").env("PATH", &path)
            .args(["prove", "--level", "zut", "--json"]).output().unwrap();
        let detail = format!("call {call}: stdout={:?}, stderr={:?}",
            String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(out.status.code(), Some(4), "{detail}");
        let stdout = out.stdout.strip_suffix(b"\n").unwrap_or_else(|| panic!("missing trailing newline: {detail}"));
        let value: serde_json::Value = serde_json::from_slice(stdout)
            .unwrap_or_else(|error| panic!("invalid JSON: {error}; {detail}"));
        assert_eq!(value["exit"], 4, "{detail}");
        assert_eq!(value["ran"], 0, "{detail}");
        let refusal = value["refusal"].as_str().unwrap();
        assert!(refusal.contains("Ting not ready, nothing run:") && refusal.contains("did not read in time"), "{detail}");
        assert_eq!(value["fault"]["reason"], "ting-not-ready", "{detail}");
        assert_fault_matches_refusal(&value);
    }
}

fn assert_fault_matches_refusal(value: &serde_json::Value) {
    let line = value["refusal"].as_str().unwrap().lines().last().unwrap();
    let (reason, slower_path) = line.strip_prefix("tool fault: ").unwrap()
        .split_once("; slower path: ").unwrap();
    assert!(!reason.is_empty(), "{value}");
    assert!(!slower_path.is_empty(), "{value}");
    assert_eq!(value["fault"], serde_json::json!({"reason": reason, "slower_path": slower_path}), "{value}");
}

#[test]
fn plain_config_error_is_json_exit_four_for_prove_and_proven() {
    let fixture = Fixture::new();
    fixture.config("[");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "zut"], 4);
        assert!(value["refusal"].as_str().unwrap().contains("jin.toml"), "{verb}: {value}");
        assert_fault_matches_refusal(&value);
    }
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
        assert_fault_matches_refusal(&value);
        assert_eq!(value["fault"]["reason"], "unknown-level");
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
        assert_fault_matches_refusal(&value);
        assert_eq!(value["fault"]["reason"], "usage");
        if verb == "prove" {
            assert_eq!(value["fault"], serde_json::json!({
                "reason": "usage",
                "slower_path": "cjin prove --level <word> --zone <one of the zones listed>"
            }));
        }
    }
}
