use serde_json::json;

use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::{DurationWord, Durations, Receipt, TimePart};

#[test]
fn each_time_reads_back_from_its_word_and_number() {
    use DurationWord::{InvalidOrder, Measured as M, NotApplicable, NotObserved, Pending};
    let time = |wall_seconds, cpu_seconds, build_seconds| TimePart {
        started_ms: 1000, wall_seconds, cpu_seconds, build_seconds, load: Some(2.0),
    };
    type Row = (&'static str, Option<Durations>, serde_json::Value, TimePart);
    let rows: [Row; 8] = [
        ("no words", None, json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), time(1.5, 0.25, None)),
        ("no words build absent", None, json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"load":2.0}), time(1.5, 0.25, None)),
        ("no words build measured", None, json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0}), time(1.5, 0.25, Some(3.0))),
        ("all measured, zero", Some(Durations { wall: M, cpu: M, build: M }), json!({"started_ms":1000,"wall_seconds":0.0,"cpu_seconds":0.0,"build_seconds":0.0,"load":2.0}), time(0.0, 0.0, Some(0.0))),
        ("wall pending", Some(Durations { wall: Pending, cpu: M, build: M }), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0}), time(0.0, 0.25, Some(3.0))),
        ("cpu not observed", Some(Durations { wall: M, cpu: NotObserved, build: M }), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":null,"build_seconds":3.0,"load":2.0}), time(1.5, 0.0, Some(3.0))),
        ("build not applicable", Some(Durations { wall: M, cpu: M, build: NotApplicable }), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), time(1.5, 0.25, None)),
        ("nothing measured", Some(Durations { wall: InvalidOrder, cpu: Pending, build: NotObserved }), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":null,"build_seconds":null,"load":2.0}), time(0.0, 0.0, None)),
    ];
    for (case, words, text_time, expected) in rows {
        let mut value = serde_json::to_value(fixture_receipt()).unwrap();
        value["time"] = text_time;
        if let Some(words) = &words {
            value["durations"] = serde_json::to_value(words).unwrap();
        }
        let back: Receipt = serde_json::from_value(value).unwrap();
        assert_eq!((back.time, back.durations), (expected, words), "{case}");
    }
}

#[test]
fn inconsistent_duration_text_is_refused() {
    let base = serde_json::to_value(fixture_receipt()).unwrap();
    let measured = json!({"wall":"measured","cpu":"measured","build":"not_observed"});
    let pending = json!({"wall":"pending","cpu":"measured","build":"not_observed"});
    type Row = (&'static str, Option<serde_json::Value>, serde_json::Value, &'static str);
    let rows: [Row; 12] = [
        ("old wall null", None, json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("old wall missing", None, json!({"started_ms":1000,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("old cpu null", None, json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":null,"build_seconds":null,"load":2.0}), "time.cpu_seconds"),
        ("old cpu missing", None, json!({"started_ms":1000,"wall_seconds":1.5,"build_seconds":null,"load":2.0}), "time.cpu_seconds"),
        ("measured wall null", Some(measured.clone()), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("measured wall missing", Some(measured.clone()), json!({"started_ms":1000,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("measured cpu missing", Some(json!({"wall":"measured","cpu":"measured","build":"measured"})), json!({"started_ms":1000,"wall_seconds":1.5,"build_seconds":3.0,"load":2.0}), "time.cpu_seconds"),
        ("measured build null", Some(json!({"wall":"measured","cpu":"measured","build":"measured"})), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.build_seconds"),
        ("unmeasured wall number", Some(pending.clone()), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("unmeasured wall missing", Some(pending), json!({"started_ms":1000,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("not observed wall missing", Some(json!({"wall":"not_observed","cpu":"measured","build":"not_observed"})), json!({"started_ms":1000,"cpu_seconds":0.25,"build_seconds":null,"load":2.0}), "time.wall_seconds"),
        ("unmeasured build missing", Some(measured), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"load":2.0}), "time.build_seconds"),
    ];
    let mut failed = Vec::new();
    for (case, words, time, key) in rows {
        let result = std::panic::catch_unwind(|| {
            let mut value = base.clone();
            value["time"] = time;
            if let Some(words) = words { value["durations"] = words; }
            let result = serde_json::from_value::<Receipt>(value);
            assert!(result.is_err(), "{case}: accepted invalid time");
            let error = result.unwrap_err().to_string();
            assert!(error.contains(key), "{case}: {error}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_text_without_only_reads_back_with_no_names_and_one_with_it_reads_its_names() {
    // FIXTURE_TEXT is a text written before `only`; given its id, as a stored text has it.
    let mut value: serde_json::Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    value["id"] = json!("6eaa04fe3e6e095c");
    let old: Receipt = serde_json::from_value(value.clone()).unwrap();
    assert_eq!((old.selection.as_str(), old.only), ("all", None), "a receipt written before `only`");
    value["selection"] = json!("only");
    value["only"] = json!(["t::a", "t::b"]);
    let named: Receipt = serde_json::from_value(value).unwrap();
    assert_eq!(named.only, Some(vec!["t::a".to_owned(), "t::b".to_owned()]));
}
