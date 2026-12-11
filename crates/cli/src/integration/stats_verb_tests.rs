use super::run_verb_support_tests::invoke_in;
use super::scratch_repo::Scratch;
use std::fs;

#[test]
fn stats_reports_savings_in_window_and_by_repository() {
    let folder = Scratch::new();
    let home = Scratch::new();
    home.write(".local/state/ccjin/runs.jsonl", concat!(
        "{\"time\":\"1970-01-10T00:00:00Z\",\"top\":\"/work/alpha\",\"folder\":\"/work/alpha\",\"checks\":[]}\n",
        "{\"time\":\"1970-01-10T00:00:00Z\",\"top\":\"/work/beta\",\"folder\":\"/work/beta\",\"checks\":[]}\n",
    ));
    home.write(".local/state/ccjin/savings.jsonl", concat!(
        "{\"time\":\"1970-01-10T00:00:00Z\",\"top\":\"/work/alpha\",\"folder\":\"/work/alpha/sub\",",
        "\"verb\":\"run\",\"output_tokens\":20,\"baseline_tokens\":100}\n",
        "{\"time\":\"1970-01-10T00:00:00Z\",\"top\":\"/work/beta\",\"folder\":\"/work/beta\",",
        "\"verb\":\"run\",\"output_tokens\":5,\"baseline_tokens\":50}\n",
        "{\"time\":\"1970-01-10T00:00:00Z\",\"top\":null,\"folder\":\"/work\",",
        "\"verb\":\"run\",\"output_tokens\":10,\"baseline_tokens\":40}\n",
        "{\"time\":\"1970-01-10T00:00:00Z\",\"folder\":\"/work\",",
        "\"verb\":\"run\",\"output_tokens\":3,\"baseline_tokens\":10}\n",
        "{\"time\":\"1970-01-10T00:00:00Z\",\"top\":\"/work/alpha\",\"folder\":\"/work/alpha\",",
        "\"verb\":\"run\",\"output_tokens\":50,\"baseline_tokens\":10}\n",
        "{\"time\":\"1970-01-08T00:00:00Z\",\"top\":\"/work/alpha\",\"folder\":\"/work/alpha\",",
        "\"verb\":\"run\",\"output_tokens\":0,\"baseline_tokens\":999}\n",
    ));
    for json in [true, false] {
        let mut args = vec!["stats".to_owned(), "--since".to_owned(), "2d".to_owned()];
        if json { args.push("--json".to_owned()); }
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = crate::run_main_env(
            &args,
            &crate::seam::Wired,
            &folder.0,
            Some(&home.0),
            None,
            None,
            None,
            864_000,
            &crate::moot::MootEnv::default(),
            &mut out,
            &mut err,
        );
        let out = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{out} {err:?}");
        if json {
            let stats: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(stats["tokens_saved"], 162, "{out}");
            assert!(stats["tokens_estimate"].as_str().is_some_and(|s| !s.is_empty()), "{out}");
            let repos = stats["repositories"].as_array().unwrap();
            assert_eq!(repos.len(), 2, "{out}");
            for (name, expected) in [("alpha", 80), ("beta", 45)] {
                let repo = repos.iter().find(|repo| repo["name"] == name).unwrap();
                assert_eq!(repo["tokens_saved"], expected, "{out}");
            }
        } else {
            assert!(out.lines().any(|line| {
                line.starts_with("ccjin run on this machine since ") && line.contains("≈ 162 tokens saved (estimate)")
            }), "{out}");
            for (prefix, expected) in [("  alpha: ", "≈ 80 tokens saved (estimate)"),
                                       ("  beta: ", "≈ 45 tokens saved (estimate)")] {
                assert!(out.lines().any(|line| line.starts_with(prefix) && line.contains(expected)), "{out}");
            }
        }
    }
}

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
    assert_eq!(text.lines().count(), 3, "an exit-2 run writes no line");
    let config = home.0.join(".config/ccjin/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "stats = false\n").unwrap();
    let (code, out, err) = invoke_in(&repo, &home, &["run"], None);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(fs::read_to_string(log).unwrap(), text);
}
