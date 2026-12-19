// codechi:test zut
use crate::{Reason, RunError};

#[test]
fn no_result_preserves_the_reason() {
    for (input, reason) in [
        (Reason::Exit(3), Reason::Exit(3)),
        (Reason::Signal("SIGKILL".into()), Reason::Signal("SIGKILL".into())),
    ] {
        assert_eq!(RunError::no_result("p:t", input), RunError::Unknown {
            message: "unknown test p:t".into(),
            reason,
        });
    }
}
