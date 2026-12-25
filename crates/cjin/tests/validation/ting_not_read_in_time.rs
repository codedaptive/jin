// codechi:test validation
use crate::fixture::Fixture;
use crate::throwaway_repo::throwaway_repo;

#[cfg(unix)]
#[test]
fn prove_json_with_ting_not_read_in_time_stops_with_ting_not_ready() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let repo = throwaway_repo(&[
        ("jin.toml", "levels = [\"zut\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n"),
        ("z/test_a.py", "def test_a():\n    assert 1 == 1\n\ndef test_b():\n    assert 2 == 2\n"),
    ]);
    let test_file = repo.path().join("z/test_a.py");
    std::fs::write(&test_file, "def test_a():\n    assert 3 == 3\n\ndef test_b():\n    assert 2 == 2\n").unwrap();

    let bin = fixture.0.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let ting = bin.join("ccting");
    std::fs::write(&ting, concat!(
        "#!/bin/sh\n",
        "if [ \"$1\" = status ]; then\n",
        "  printf '%s\\n' '{\"initialized\":true,\"projectPath\":\"'\"$3\"'\",\"version\":\"1.1.4\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":false},\"notReadInTime\":[\"filesNeedingReindex\"]}'\n",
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
        assert!(!stdout.ends_with(b"\n"), "{detail}");
        let value: serde_json::Value = serde_json::from_slice(stdout)
            .unwrap_or_else(|error| panic!("invalid JSON: {error}; {detail}"));
        assert_eq!(value["exit"], 4, "{detail}");
        assert_eq!(value["ran"], 0, "{detail}");
        assert_eq!(value["fault"], serde_json::json!({"reason": "ting-not-ready", "slower_path": "The same command once Ting is ready"}), "{detail}");
        assert_eq!(value["refusal"].as_str().unwrap().lines().next(), Some("Ting not ready, nothing run: Ting's index is incomplete: ccting status did not read in time: filesNeedingReindex"), "{detail}");
    }
}
