// codechi:test zut
use super::mask_quoted_failure;

#[test]
fn masks_only_named_blocks_and_preserves_positions() {
    let mut failures = Vec::new();
    for (row, input, expected) in [
        ("list ends quote", "test b ... FAILED\n---- b stdout ----\nok\nfailures:\nFAILED",
            "test b ... FAILED\n\n\nfailures:\nFAILED"),
        ("unknown header ends quote", "test b ... FAILED\n---- b stdout ----\nxok\n---- c stdout ----\nok",
            "test b ... FAILED\n\n\n---- c stdout ----\nok"),
        ("bare list", "failures:\nz ok\nw FAILED", "failures:\nz ok\nw FAILED"),
        ("through section end", "test a ... xFAILED\n---- a stdout ----\nignored", "test a ... xFAILED\n\n"),
    ] {
        let got = mask_quoted_failure(&input.split('\n').collect::<Vec<_>>()).join("\n");
        if got != expected {
            failures.push(format!("{row}: got {got:?}; expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
