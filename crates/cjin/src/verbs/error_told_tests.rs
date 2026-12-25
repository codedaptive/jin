// codechi:test zut

#[test]
fn error_told() {
    let stopped = cjin_runner::told_to_stop("pytest");
    let unsaved = format!("4:{stopped}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p");
    let saved = "cjin was told to stop: it ended 1 run and launched nothing more. What finished is saved.";
    let unkept = "cjin was told to stop: it ended 1 run and launched nothing more. What finished is not kept.";
    let none = "cjin was told to stop: it ended 0 runs and launched nothing more.";
    let told: &dyn Fn(usize) -> Option<String> =
        &|ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
    let silent: &dyn Fn(usize) -> Option<String> = &|_| None;
    for (row, error, lost, said, expected) in [
        ("ended 1, saved", stopped.as_str(), false, told, Some(saved)),
        ("ended 1, save lost", stopped.as_str(), true, told, Some(unkept)),
        ("ended 1, save failed in the error", unsaved.as_str(), false, told, Some(unkept)),
        ("ended 0", "4:git failed", false, told, Some(none)),
        ("not told to stop", stopped.as_str(), false, silent, None),
    ] {
        assert_eq!(super::error_told::error_told(error, lost, said).as_deref(), expected, "{row}");
    }
}
