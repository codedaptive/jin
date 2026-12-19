use super::build_stop::build_stop;

#[test]
fn only_findings_stop_init() {
    for (fatal, expected) in [
        ("1:Cargo build failed with exit 101: err",
         Some("1:cjin init stopped and wrote nothing:\nCargo build failed with exit 101: err")),
        ("1:x tests y, which no longer exists...\nerr",
         Some("1:cjin init stopped and wrote nothing:\nx tests y, which no longer exists...\nerr")),
        ("4:cargo not found\ntool fault: tool-missing; slower path: install cargo", None),
        ("4:listing refused\ntool fault: internal; slower path: run the tests", None),
    ] {
        assert_eq!(build_stop(fatal).as_deref(), expected, "{fatal}");
    }
}
