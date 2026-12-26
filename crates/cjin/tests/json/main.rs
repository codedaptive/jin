// codechi:test rit
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[path = "../support/ready_ting.rs"]
mod ready_ting;
#[path = "../support/cjin_under_test.rs"]
mod cjin_under_test;
#[cfg(unix)]
#[path = "../support/file_bytes.rs"]
mod file_bytes;
mod doc_test_id;
use doc_test_id::governor_doc_test_id;
mod fixture;
mod fixture_run;
mod fixture_store;
use cjin_store::{DamagedRecord, Observation, Recorded};
use fixture::Fixture;
mod forget;
#[cfg(unix)]
mod prepare_stop;
mod read_only;
mod stored_build;
mod tests_for;
mod throwaway_repo;
mod unusable_store;
use throwaway_repo::throwaway_repo;

const PY_TEST: &str = "# codechi:test zut\ndef test_a():\n    assert True\n";

fn split(records: &[Recorded]) -> (Vec<&DamagedRecord>, Vec<&Observation>) {
    let (mut damaged, mut read) = (Vec::new(), Vec::new());
    for record in records {
        match record {
            Recorded::Damaged(record) => damaged.push(record),
            Recorded::Read(record) => read.push(record),
        }
    }
    (damaged, read)
}

fn assert_unknown_outcome(observed: &[Recorded]) -> &str {
    let (damaged, read) = split(observed);
    assert!(matches!(damaged.as_slice(), [record] if !record.id.is_empty() && record.reason == "unknown outcome"), "{observed:?}");
    assert!(read.is_empty(), "{observed:?}");
    &damaged[0].id
}

fn python_repo() -> (Fixture, tempfile::TempDir) {
    let fixture = Fixture::new();
    let repo = tempfile::tempdir().unwrap();
    std::fs::create_dir(repo.path().join("z")).unwrap();
    std::fs::write(repo.path().join("jin.toml"), "levels = ['zut']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['z']\n").unwrap();
    std::fs::write(repo.path().join("z/test_a.py"), PY_TEST).unwrap();
    std::fs::write(repo.path().join("z/data"), "input").unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"],
    ] {
        assert!(std::process::Command::new("git").current_dir(repo.path()).args(args).status().unwrap().success());
    }
    (fixture, repo)
}

fn fake_command(fixture: &Fixture) -> std::process::Command {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    let fake = fixture.0.join("fake-ccting");
    std::fs::write(&fake, "#!/bin/sh\nexit 2\n").unwrap();
    #[cfg(unix)]
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut command = fixture.command();
    command.env("CJIN_CCTING", fake).env("CCTING_STATE_DIR", fixture.0.join("ting"));
    command
}

#[cfg(unix)]
#[test]
fn prove_json_with_nothing_to_run_is_one_document() {
    let fixture = Fixture::new();
    let repo = throwaway_repo(&[("jin.toml", "levels = ['zut']\n"), ("file.txt", "one file\n")]);
    let ting = scratch_ting::ScratchTing::new();
    ready_ting::ready_ting(&ting);
    let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .env("CJIN_CCTING", ting.wrapper()).args(["prove", "--level", "zut", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stdout = out.stdout.strip_suffix(b"\n").unwrap();
    let value: serde_json::Value = serde_json::from_slice(stdout).unwrap();
    assert_eq!(value["exit"], 0);
    assert_eq!(value["ran"], 0);
    assert_eq!(value["tests"], serde_json::json!([]));
    assert!(value["size"].as_str().unwrap().starts_with("size: this proof runs no test."), "{value}");
    assert!(value["fault"].is_null(), "{value}");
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
    let repo = throwaway_repo(&[("file.txt", "one file\n")]);
    fixture.config("[");
    for verb in ["prove", "proven"] {
        let value = fixture.run(repo.path(), &[verb, "--level", "zut"], 4);
        assert!(value["refusal"].as_str().unwrap().contains("jin.toml"), "{verb}: {value}");
        assert_fault_matches_refusal(&value);
        assert_eq!(value["fault"]["reason"], "bad-config", "{verb}: {value}");
    }
}

#[test]
fn an_unlisted_level_is_an_unknown_level_fault_before_anything_runs() {
    let fixture = Fixture::new();
    let repo = throwaway_repo(&[("file.txt", "one file\n")]);
    fixture.config("levels=['zut','zit']");
    for verb in ["prove", "proven"] {
        let out = fake_command(&fixture).current_dir(repo.path()).args([verb, "--level", "top", "--json"]).output().unwrap();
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
    let repo = throwaway_repo(&[("file.txt", "one file\n")]);
    fixture.config("levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']");
    for verb in ["prove", "proven"] {
        let out = fake_command(&fixture).current_dir(repo.path()).args([verb, "--level", "zut", "--zone", "nowhere", "--json"]).output().unwrap();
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
