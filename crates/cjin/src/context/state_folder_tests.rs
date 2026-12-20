use std::path::PathBuf;

#[test]
fn state_folder_from_uses_only_given_inputs() {
    let cases = [
        ("state directory wins", Some("/scratch/state"), Some("/scratch/home"), Ok("/scratch/state")),
        #[cfg(not(windows))]
        ("empty state directory falls through", Some(""), Some("/scratch/home"), Ok("/scratch/home/.local/state/ccjin")),
        #[cfg(not(windows))]
        ("unset state directory uses given home", None, Some("/scratch/home"), Ok("/scratch/home/.local/state/ccjin")),
        ("no home", None, None, Err(())),
    ];
    for (label, state_dir, home, expected) in cases {
        let actual = super::state_folder_from(state_dir.map(Into::into), None, home.map(Into::into), None);
        match expected {
            Ok(path) => assert_eq!(actual, Ok(PathBuf::from(path)), "{label}"),
            Err(()) => {
                let error = actual.expect_err(label);
                assert!(error.starts_with("4:") && error.contains("CJIN_STATE_DIR"), "{label}: {error}");
            }
        }
    }
}
