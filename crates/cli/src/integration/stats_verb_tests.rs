use super::run_verb_support_tests::invoke_in;
use super::scratch_repo::Scratch;
use std::fs;

#[test]
fn run_records_and_stats_without_a_session() {
    let repo = Scratch::fixture();
    let home = Scratch::new();
    let log = home.0.join(".local/state/ccjin/runs.jsonl");
    for answered in [false, true, true] {
        let (code, out, err) = invoke_in(&repo, &home, &["run", "--json"], None);
        assert_eq!(code, 0, "{out} {err}");
        let result: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(result["checks"][0]["answered"], answered);
    }
    let text = fs::read_to_string(&log).unwrap();
    let lines: Vec<serde_json::Value> = text.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(lines.len(), 3);
    for (line, answered) in lines.iter().zip([false, true, true]) {
        let obj = line.as_object().unwrap();
        assert_eq!(obj.len(), 4);
        for key in ["time", "top", "folder", "checks"] { assert!(obj.contains_key(key), "{line}"); }
        assert_eq!(line["folder"], repo.0.display().to_string());
        let check = line["checks"][0].as_object().unwrap();
        assert_eq!(check.len(), 6);
        for key in ["id", "receipt", "answered", "verdict", "started_ms", "wall_seconds"] { assert!(check.contains_key(key), "{line}"); }
        assert_eq!(check["answered"], answered);
    }
    let wall = lines[0]["checks"][0]["wall_seconds"].as_f64().unwrap().round();
    let (code, out, err) = invoke_in(&repo, &home, &["stats", "--json"], None);
    assert_eq!(code, 0, "{out} {err}");
    let stats: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(stats["calls"], 3);
    assert_eq!(stats["checks_run"], 1);
    assert_eq!(stats["checks_answered"], 1);
    assert_eq!(stats["seconds_saved"].as_f64(), Some(wall));
    let (code, out, err) = invoke_in(&repo, &home, &["run", "no-such-check"], None);
    assert_eq!(code, 2, "{out} {err}");
    let text = fs::read_to_string(&log).unwrap();
    assert_eq!(text.lines().count(), 4);
    let last: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(last["checks"], serde_json::json!([]));
    let config = home.0.join(".config/ccjin/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "stats = false\n").unwrap();
    let (code, out, err) = invoke_in(&repo, &home, &["run"], None);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(fs::read_to_string(log).unwrap(), text);
}
