// The broken lines are written from the messages node, npm and vitest print for each case; the ordinary run is the
// real recorded vitest 4.1.12 output in samples/passed.txt.

use super::BROKEN_PHRASES;
use crate::broken::find_broken;

#[test]
fn each_broken_phrase_is_found_in_a_run() {
    for line in [
        "Error: ENOSPC: no space left on device, write",
        "Error: EMFILE: too many open files, watch '/tmp/app/src'",
        "Error: [vitest-pool]: Timeout starting forks runner.",
        "Error: [vitest-pool]: Failed to start threads worker for test files /tmp/app/src/sum.test.ts.",
        "npm error could not determine executable to run",
        "error Command \"vitest\" not found.",
        "npm ERR! network request to https://registry.npmjs.org/vitest failed",
        "npm error network request to https://registry.npmjs.org/vitest failed, reason: getaddrinfo EAI_AGAIN",
        "Error: getaddrinfo EAI_AGAIN registry.npmjs.org",
    ] {
        let output = format!("\n RUN  v4.1.12 /tmp/app\n\n{line}\n");
        assert_eq!(find_broken(&output, BROKEN_PHRASES, &[]), Some(line.to_string()), "{line}");
    }
}

#[test]
fn an_ordinary_run_has_no_broken_phrase() {
    assert_eq!(find_broken(include_str!("samples/passed.txt"), BROKEN_PHRASES, &[]), None);
}
