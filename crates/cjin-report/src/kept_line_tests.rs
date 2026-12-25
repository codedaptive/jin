// codechi:test zut
use crate::kept_line::kept_line;

const CORE_TOLD: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work. test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const CORE_TOLD_UNKEPT: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work. test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call. What finished is not kept.";
const CORE_TOLD_SAVED: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work. test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call. What finished is saved.";
const CORE_TOLD_TING: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work. ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";

#[test]
fn kept_line_says_once_whether_what_finished_is_kept() {
    for (line, kept, expected) in [
        (CORE_TOLD, false, CORE_TOLD_UNKEPT),
        ("test was stopped at the bound --within gave this invocation", false,
         "test was stopped at the bound --within gave this invocation. What finished is not kept."),
        ("ccting reach was stopped at the bound --within gave this invocation, with every process it started.", false,
         "ccting reach was stopped at the bound --within gave this invocation, with every process it started. What finished is not kept."),
        (CORE_TOLD, true, CORE_TOLD_SAVED),
        (CORE_TOLD_UNKEPT, true, CORE_TOLD_SAVED),
        (CORE_TOLD_SAVED, false, CORE_TOLD_UNKEPT),
        (CORE_TOLD_UNKEPT, false, CORE_TOLD_UNKEPT),
        (CORE_TOLD_TING, false,
         "Jin was told to stop; 1 run ended. Run the same command again to do the work. ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept. What finished is not kept."),
        ("the bound passed. cut", true, "the bound passed. cut. What finished is saved."),
        ("the bound passed. cut. What finished is not kept.", true, "the bound passed. cut. What finished is saved."),
        ("the bound passed. cut. What finished is saved. ", true, "the bound passed. cut. What finished is saved."),
        ("cjin was told to stop: it ended 1 run and launched nothing more.", false,
         "cjin was told to stop: it ended 1 run and launched nothing more. What finished is not kept."),
    ] {
        assert_eq!(kept_line(line, kept), expected, "{line} {kept}");
    }
}
