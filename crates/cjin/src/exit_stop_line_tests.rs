// codechi:test zut
use crate::exit_stop_line::exit_stop_line;
use std::sync::atomic::AtomicBool;

#[test]
fn says_not_kept_once_a_save_failed() {
    for (failed, ending) in [(false, "what finished is saved."), (true, "what finished is not kept.")] {
        let said = AtomicBool::new(false);
        let line = exit_stop_line(&said, &AtomicBool::new(failed));
        assert!(line.as_deref().is_some_and(|line| line.ends_with(ending)), "{failed}: {line:?}");
        assert_eq!(exit_stop_line(&said, &AtomicBool::new(failed)), None, "{failed}");
    }
}
