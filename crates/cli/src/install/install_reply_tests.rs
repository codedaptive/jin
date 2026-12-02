use std::path::PathBuf;

use super::install_reply::install_reply;
use crate::exit::ExitStatus;
use crate::verbs::Answer;

fn answer(stdout: &str, code: u8) -> Answer {
    Answer { stdout: stdout.to_string(), code, ..Answer::default() }
}

#[test]
fn plain_lines_then_next_or_one_json_object() {
    let lines = vec!["placed /h/.local/bin/ccjin".to_string(), "ccjin: cannot install: \"x\"".to_string()];
    let paths = vec![PathBuf::from("/h/.local/bin/ccjin")];
    assert_eq!(
        install_reply("install", false, &lines, "placed", &paths, ExitStatus::Broke, "run again"),
        answer("placed /h/.local/bin/ccjin\nccjin: cannot install: \"x\"\nnext: run again\n", 5)
    );
    assert_eq!(
        install_reply("install", true, &lines, "placed", &paths, ExitStatus::Broke, "run again"),
        answer(
            "{\"verb\":\"install\",\"lines\":[\"placed /h/.local/bin/ccjin\",\"ccjin: cannot install: \\\"x\\\"\"],\
             \"placed\":[\"/h/.local/bin/ccjin\"],\"exit\":5,\"next\":\"run again\"}\n",
            5
        )
    );
    assert_eq!(
        install_reply("uninstall", false, &[], "removed", &[], ExitStatus::Proven, "nothing to do"),
        answer("next: nothing to do\n", 0)
    );
    assert_eq!(
        install_reply("uninstall", true, &[], "removed", &[], ExitStatus::Usage, "ccjin help"),
        answer("{\"verb\":\"uninstall\",\"lines\":[],\"removed\":[],\"exit\":2,\"next\":\"ccjin help\"}\n", 2)
    );
}
