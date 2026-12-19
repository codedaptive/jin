use super::build_stop::build_stop;

#[test]
fn build_errors_stop_init() {
    for (fatal, expected) in [
        ("4:build failed\ntool fault: internal; slower path: run the tests",
         "1:a runner's build failed, so cjin init wrote nothing:\ncrates/a: Cargo build failed with exit 101: err"),
        ("1:x tests y, which no longer exists...\nerr",
         "1:a runner's build failed, so cjin init wrote nothing:\nx tests y, which no longer exists...\nerr"),
    ] {
        assert_eq!(build_stop(fatal, &["crates/a: Cargo build failed with exit 101: err".into()]), expected, "{fatal}");
    }
}
