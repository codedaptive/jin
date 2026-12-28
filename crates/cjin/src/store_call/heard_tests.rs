// codechi:test zut
use super::*;
use cjin_store::ReadOnlyRefusal;

#[test]
fn heard() {
    let refusal = ReadOnlyRefusal::new("learn_program").to_string();
    for (line, handled, refused, unusable) in [
        (refusal.clone(), true, true, false),
        (cjin_cases::ToolFault::read_only_refusal("save_runs"), true, true, false),
        (Unusable::new(refusal).to_string(), true, true, false),
        (Unusable::new("broken").to_string(), true, false, true),
        ("plain".into(), false, false, false),
    ] {
        let call = StoreCall::saying(|_| {});
        assert_eq!(call.heard(&line), handled, "{line}");
        assert_eq!(call.refusal().is_some(), refused, "{line}");
        assert_eq!(call.unusable(), unusable, "{line}");
    }
}
