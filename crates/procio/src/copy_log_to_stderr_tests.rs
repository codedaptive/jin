// In the integration group: it calls a real File::open on a filesystem path, and scripts/test_one.sh's integration
// group runs the library's `integration::` modules.
mod integration {
    use std::path::Path;

    use crate::copy_log_to_stderr::copy_log_to_stderr;

    #[test]
    fn a_log_that_cannot_be_opened_returns_from_unchanged() {
        let log = Path::new("/nonexistent-tensile-procio-copy-log-to-stderr/output.log");
        let rows: [(&str, u64, u64); 2] = [("from 0", 0, 0), ("from 5", 5, 5)];
        for (case, from, want) in rows {
            assert_eq!(copy_log_to_stderr(log, from), want, "{case}");
        }
    }
}
