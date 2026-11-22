use super::{Repeated, ReproducesPart};

#[test]
fn its_json_is_repeats_tolerance_and_agreed() {
    let part = ReproducesPart { repeats: Repeated::Receipt("0123456789abcdef".into()), tolerance: 0.1, agreed: false };
    let text = r#"{"agreed":false,"repeats":{"receipt":"0123456789abcdef"},"tolerance":0.1}"#;
    assert_eq!(serde_json::to_value(&part).unwrap().to_string(), text);
    assert_eq!(serde_json::from_str::<ReproducesPart>(text).unwrap(), part);
}
