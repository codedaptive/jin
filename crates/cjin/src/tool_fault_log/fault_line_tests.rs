// codechi:test zut
use super::{fault_line, FaultMet};
use std::time::{Duration, UNIX_EPOCH};

const START: &str = r#"{"time": "2026-12-18T19:20:00Z", "tool": "ccjin", "version": "2.1.1 (fb7aba6502bc)", "reason": "usage", "folder": ""#;
const END: &str = "\", \"minutes_lost\": 1.5}\n";

#[test]
fn the_line_is_the_one_dans_writer_makes() {
    for (case, call_start, met, reason, folder, expected, bytes) in [
        (
            "the contract's example", 1_797_621_510, 90, "usage".to_string(), "/r".to_string(),
            "{\"time\": \"2026-12-18T19:20:00Z\", \"tool\": \"ccjin\", \"version\": \"2.1.1 (fb7aba6502bc)\", \"reason\": \"usage\", \"folder\": \"/r\", \"minutes_lost\": 1.5}\n".to_string(),
            141,
        ),
        (
            "escaped folder", 1_797_621_510, 90, "usage".into(), "/café/\u{1F600}/\u{7f}\"\\\t\u{1}".into(),
            format!("{START}{}{END}", r#"/caf\u00e9/\ud83d\ude00/\u007f\"\\\t\u0001"#),
            181,
        ),
        (
            "over-long folder", 1_797_621_510, 90, "usage".into(), format!("/{}/end", "a".repeat(3000)),
            format!("{START}{}/end{END}", "a".repeat(1905)),
            2048,
        ),
        (
            "over-long non-ASCII folder", 1_797_621_510, 90, "usage".into(), format!("/{}/end", "é".repeat(1000)),
            format!("{START}{}/end{END}", r"\u00e9".repeat(317)),
            2045,
        ),
        (
            "over-long reason", 1_797_621_510, 90, "r".repeat(300), "/r".into(),
            format!("{}/r{END}", START.replace("usage", &"r".repeat(254))),
            390,
        ),
        (
            "minutes floored on a leap day", 1_835_481_510, 89, "usage".into(), "/r".into(),
            format!("{}/r\", \"minutes_lost\": 1.4}}\n", START.replace("2026-12-18T19:20:00Z", "2028-02-29T23:59:59Z")),
            141,
        ),
        (
            "minutes floored just under two", 1_797_621_481, 119, "usage".into(), "/r".into(),
            format!("{START}/r\", \"minutes_lost\": 1.9}}\n"),
            141,
        ),
        (
            "met at the start", 1_797_621_600, 0, "usage".into(), "/r".into(),
            format!("{START}/r\", \"minutes_lost\": 0.0}}\n"),
            141,
        ),
    ] {
        let fault = FaultMet { tool: "ccjin", reason, subject: None, met: Duration::from_secs(met) };
        let line = fault_line(&fault, UNIX_EPOCH + Duration::from_secs(call_start), "2.1.1 (fb7aba6502bc)", &folder);
        assert_eq!(line, expected, "{case}");
        assert_eq!(line.len(), bytes, "{case}");
    }
}
