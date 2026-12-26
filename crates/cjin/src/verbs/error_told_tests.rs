// codechi:test zut

#[test]
fn error_told() {
    let stopped = "pytest was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let unsaved = format!("4:{stopped}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p");
    let saved = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    let unkept = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    let none = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    let told: &dyn Fn(usize) -> Option<String> =
        &|ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
    let silent: &dyn Fn(usize) -> Option<String> = &|_| None;
    for (row, error, lost, ended, wrote, said, expected) in [
        ("ended 1, saved", stopped, false, 1, true, told, Some(saved)),
        ("ended 1, save lost", stopped, true, 1, true, told, Some(unkept)),
        ("ended 1, save failed in the error", unsaved.as_str(), false, 1, true, told, Some(unkept)),
        ("ended 0", "4:git failed", false, 0, true, told, Some(none)),
        ("not told to stop", stopped, false, 1, true, silent, None),
        ("init wrote nothing", stopped, false, 1, false, told, Some("Jin was told to stop; it ended 1 run and launched nothing more.")),
    ] {
        assert_eq!(super::error_told::error_told(error, lost, ended, wrote, said).as_deref(), expected, "{row}");
    }
}
