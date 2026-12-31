// codechi:test zut
use crate::kept_line::kept_line;

const CORE_TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const CORE_TOLD_UNKEPT: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
const CORE_TOLD_SAVED: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";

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
        ("the bound passed. cut", true, "the bound passed. cut. What finished is saved."),
        ("the bound passed. cut. What finished is not kept.", true, "the bound passed. cut. What finished is saved."),
        ("the bound passed. cut. What finished is saved. ", true, "the bound passed. cut. What finished is saved."),
        ("the bound passed. Repeat the same command.", true,
         "the bound passed. What finished is saved. Repeat the same command."),
        ("the bound passed. What finished is saved. Repeat the same command.", false,
         "the bound passed. What finished is not kept. Repeat the same command."),
        ("the bound passed. What finished is not kept. Repeat the same command. ", false,
         "the bound passed. What finished is not kept. Repeat the same command."),
    ] {
        assert_eq!(kept_line(line, kept), expected, "{line} {kept}");
    }
}
