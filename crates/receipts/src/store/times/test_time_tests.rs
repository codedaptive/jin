use serde_json::json;

use super::TestTime;

#[test]
fn test_time_json_shape() {
    let time = TestTime { name: "tests/zone.rs".into(), wall_seconds: 3.5 };
    let value = json!({"name": "tests/zone.rs", "wall_seconds": 3.5});
    assert_eq!(serde_json::to_value(&time).unwrap(), value);
    assert_eq!(serde_json::from_value::<TestTime>(value).unwrap(), time);
}
