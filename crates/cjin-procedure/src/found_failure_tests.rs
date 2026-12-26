// codechi:test zut
use crate::found_failure::found_failure;
use cjin_runner::{RunFault, StopKind};

#[test]
fn found_failure_reads_the_text_after_the_exit_1_tag() {
    for (label, result, expected) in [
        ("a found failure", Err(RunFault::Failed("1:a does not compile".into())), Some("a does not compile")),
        ("every line after the tag", Err(RunFault::Failed("1:Ting not ready: gone\nlisted".into())), Some("Ting not ready: gone\nlisted")),
        ("a tag after a tool fault's", Err(RunFault::Failed("4:1:git status: failed".into())), None),
        ("a stop is no found failure", Err(RunFault::Stopped(StopKind::Ended, "1:a was stopped".into())), None),
        ("no error", Ok(()), None),
    ] {
        assert_eq!(found_failure(&result), expected, "{label}");
    }
}
