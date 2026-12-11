use serde_json::json;

use super::fixture_receipt::fixture_receipt;
use super::{DurationWord, Durations};

#[test]
fn each_time_has_its_number_only_when_its_word_is_measured() {
    use DurationWord::{InvalidOrder, Measured, NotApplicable, NotObserved, Pending};
    type Row = (&'static str, Durations, (f64, f64, Option<f64>), serde_json::Value, serde_json::Value);
    let rows: [Row; 15] = [
        ("wall measured", Durations { wall: Measured, cpu: Measured, build: Measured }, (0.0, 0.25, Some(3.0)), json!({"wall":"measured","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":0.0,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("wall pending", Durations { wall: Pending, cpu: Measured, build: Measured }, (9.0, 0.25, Some(3.0)), json!({"wall":"pending","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("wall not observed", Durations { wall: NotObserved, cpu: Measured, build: Measured }, (9.0, 0.25, Some(3.0)), json!({"wall":"not_observed","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("wall not applicable", Durations { wall: NotApplicable, cpu: Measured, build: Measured }, (9.0, 0.25, Some(3.0)), json!({"wall":"not_applicable","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("wall invalid order", Durations { wall: InvalidOrder, cpu: Measured, build: Measured }, (9.0, 0.25, Some(3.0)), json!({"wall":"invalid_order","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":null,"cpu_seconds":0.25,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("cpu measured", Durations { wall: Measured, cpu: Measured, build: Measured }, (1.5, 0.0, Some(3.0)), json!({"wall":"measured","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.0,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("cpu pending", Durations { wall: Measured, cpu: Pending, build: Measured }, (1.5, 7.0, Some(3.0)), json!({"wall":"measured","cpu":"pending","build":"measured"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":null,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("cpu not observed", Durations { wall: Measured, cpu: NotObserved, build: Measured }, (1.5, 7.0, Some(3.0)), json!({"wall":"measured","cpu":"not_observed","build":"measured"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":null,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("cpu not applicable", Durations { wall: Measured, cpu: NotApplicable, build: Measured }, (1.5, 7.0, Some(3.0)), json!({"wall":"measured","cpu":"not_applicable","build":"measured"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":null,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("cpu invalid order", Durations { wall: Measured, cpu: InvalidOrder, build: Measured }, (1.5, 7.0, Some(3.0)), json!({"wall":"measured","cpu":"invalid_order","build":"measured"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":null,"build_seconds":3.0,"load":2.0,"other_load":null})),
        ("build measured", Durations { wall: Measured, cpu: Measured, build: Measured }, (1.5, 0.25, Some(0.0)), json!({"wall":"measured","cpu":"measured","build":"measured"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":0.0,"load":2.0,"other_load":null})),
        ("build pending", Durations { wall: Measured, cpu: Measured, build: Pending }, (1.5, 0.25, Some(9.0)), json!({"wall":"measured","cpu":"measured","build":"pending"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0,"other_load":null})),
        ("build not observed", Durations { wall: Measured, cpu: Measured, build: NotObserved }, (1.5, 0.25, Some(9.0)), json!({"wall":"measured","cpu":"measured","build":"not_observed"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0,"other_load":null})),
        ("build not applicable", Durations { wall: Measured, cpu: Measured, build: NotApplicable }, (1.5, 0.25, Some(9.0)), json!({"wall":"measured","cpu":"measured","build":"not_applicable"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0,"other_load":null})),
        ("build invalid order", Durations { wall: Measured, cpu: Measured, build: InvalidOrder }, (1.5, 0.25, Some(9.0)), json!({"wall":"measured","cpu":"measured","build":"invalid_order"}), json!({"started_ms":1000,"wall_seconds":1.5,"cpu_seconds":0.25,"build_seconds":null,"load":2.0,"other_load":null})),
    ];
    let mut failed = Vec::new();
    for (case, words, (wall, cpu, build), expected_words, expected_time) in rows {
        let result = std::panic::catch_unwind(|| {
            let mut receipt = fixture_receipt();
            receipt.time.wall_seconds = wall;
            receipt.time.cpu_seconds = cpu;
            receipt.time.build_seconds = build;
            receipt.durations = Some(words);
            let value = serde_json::to_value(&receipt).unwrap();
            assert_eq!(value["durations"], expected_words, "{case}");
            assert_eq!(value["time"], expected_time, "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
