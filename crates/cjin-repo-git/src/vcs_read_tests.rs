// codechi:test zut
mod vcs_read {
    use crate::vcs_read::vcs_read;
    use ccvcslib::{VcsError, VcsFailure};
    use std::cell::Cell;

    #[test]
    fn a_stop_discards_both_in_flight_answers_and_refuses_new_reads() {
        let what = "git ls-files";
        let fault = |e| format!("tracked files: {e}");
        let failed = || Err::<i32, _>(VcsError::Failed(VcsFailure::new("bad", Some(128))));
        assert_eq!(vcs_read(what, |_| Ok(7), fault), Ok(7));
        assert_eq!(vcs_read(what, |_| failed(), fault), Err("tracked files: bad".into()));

        let told = Err("git ls-files was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".to_string());
        let stop_and_succeed = |_: &ccvcslib::GitVcs| {
            cjin_runner::request_stop();
            Ok(7)
        };
        let failure = vcs_read(what, |_| {
            assert_eq!(vcs_read(what, stop_and_succeed, fault), told);
            failed()
        }, fault);
        assert_eq!(failure, told);

        let called = Cell::new(false);
        let refused = vcs_read(what, |_| {
            called.set(true);
            Ok(7)
        }, fault);
        assert_eq!(refused, told);
        assert!(!called.get());
    }
}
