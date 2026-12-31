// codechi:test zut
use crate::told_to_stop::told_to_stop;
use cjin_ting::{StopKind, TingError};

#[test]
fn told_to_stop_describes_the_command_and_reason() {
    for (args, command) in [
        (&["affected", "--json"][..], "affected --json"),
        (&["query", "some_name", "-p"][..], "query some_name -p"),
    ] {
        let error = told_to_stop(args);
        let text = error.to_string();
        assert!(matches!(error, TingError::Stopped(StopKind::Told, _)), "{command}: {text}");
        assert!(text.contains(command), "{command}: {text}");
        assert!(text.contains("because Jin was told to stop"), "{command}: {text}");
        assert!(!text.contains("was stopped at the bound"), "{command}: {text}");
    }
}
