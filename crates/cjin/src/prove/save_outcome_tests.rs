// codechi:test zut
#[test]
fn save_outcome() {
    for (reason, save_result, should_run, expected) in [
        (Some("busy"), Ok(()), false, Some("store not ready, results not kept: busy")),
        (None, Ok(()), true, None),
        (None, Err("4:write failed"), true, Some("store not ready, results not kept: write failed")),
    ] {
        let mut ran = false;
        let outcome = super::save_outcome(
            reason.map(str::to_owned),
            || {
                ran = true;
                save_result.map_err(str::to_owned)
            },
        );
        assert_eq!(ran, should_run, "{reason:?} {save_result:?}");
        assert_eq!(outcome, expected.map(str::to_owned));
    }
}
