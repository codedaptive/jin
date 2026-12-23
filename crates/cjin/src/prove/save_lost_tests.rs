// codechi:test zut
use super::save_lost;

#[test]
fn save_lost_reports_the_reason() {
    for (error, expected) in [
        ("4:save_invocation: boom".to_owned(), "store not ready, results not kept: save_invocation: boom"),
        (cjin_store::Unusable::new("busy").to_string(), "store not ready, results not kept: busy"),
    ] {
        assert_eq!(save_lost(&error), expected);
    }
}
