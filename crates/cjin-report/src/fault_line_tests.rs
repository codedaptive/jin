use crate::fault_line;

#[test]
fn fault_line_contract() {
    let line = fault_line("2026-12-18T19:20:00Z", "ccjin", "1.0", "untraced", "/repo", 1.29);
    assert_eq!(line, "{\"time\":\"2026-12-18T19:20:00Z\",\"tool\":\"ccjin\",\"version\":\"1.0\",\"reason\":\"untraced\",\"folder\":\"/repo\",\"minutes_lost\":1.2}");
    let json: serde_json::Value = serde_json::from_str(&line).unwrap();
    for key in ["time", "tool", "version", "reason", "folder"] {
        assert!(json[key].is_string(), "{key}");
    }
    assert!(json["minutes_lost"].is_number());
    assert!(json["minutes_lost"].is_f64());

    let folder = "/quote\"/back\\slash/new\nline";
    let line = fault_line("t", "ccjin", "v", "untraced", folder, 0.0);
    let json: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(json["folder"].as_str(), Some(folder));

    for (minutes, expected) in [
        (1.29, "1.2"), (0.05, "0.0"), (12.0, "12.0"), (2.999, "2.9"),
        (-1.0, "0.0"), (f64::NAN, "0.0"), (f64::INFINITY, "0.0"),
    ] {
        let line = fault_line("t", "ccjin", "v", "untraced", "/repo", minutes);
        assert!(line.ends_with(&format!("\"minutes_lost\":{expected}}}")), "{minutes:?}: {line}");
    }

    for folder in ["/short/end".to_string(), format!("/{}/end", "é".repeat(3000))] {
        let line = fault_line("t", "ccjin", "v", "untraced", &folder, 0.0);
        assert!(line.len() <= 2048, "{}", line.len());
        let json: serde_json::Value = serde_json::from_str(&line).unwrap();
        let kept = json["folder"].as_str().unwrap();
        assert!(kept.ends_with("/end"));
        assert!(folder.ends_with(kept));
        if folder.len() < 100 {
            assert_eq!(kept, folder);
        }
    }
}
