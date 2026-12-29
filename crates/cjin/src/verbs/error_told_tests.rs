// codechi:test zut

#[test]
fn error_told() {
    let told: &dyn Fn(usize) -> Option<String> =
        &|ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
    let silent: &dyn Fn(usize) -> Option<String> = &|_| None;
    for (row, kept, ended, said, expected) in [
        ("one ended, nothing finished", None, 1, told, Some("Jin was told to stop; it ended 1 run and launched nothing more.")),
        ("none ended, saved", Some(true), 0, told, Some("Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved.")),
        ("none ended, not kept", Some(false), 0, told, Some("Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept.")),
        ("one ended, saved", Some(true), 1, told, Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.")),
        ("one ended, not kept", Some(false), 1, told, Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.")),
        ("none ended, nothing finished", None, 0, told, Some("Jin was told to stop; it ended 0 runs and launched nothing more.")),
        ("not told to stop, not kept", Some(false), 1, silent, None),
        ("not told to stop, saved", Some(true), 1, silent, None),
    ] {
        assert_eq!(super::error_told::error_told(kept, ended, said).as_deref(), expected, "{row}");
    }
}
