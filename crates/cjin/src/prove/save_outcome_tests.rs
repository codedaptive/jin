// codechi:test zut
use super::save_outcome;

#[test]
fn save_outcome_skips_an_unusable_store_and_distinguishes_loss_from_refusal() {
    for (reason, save_result, should_run, expected) in [
        (Some("busy"), Ok(()), false, Ok(Some("store not ready, results not kept: busy"))),
        (None, Ok(()), true, Ok(None)),
        (None, Err("4:write failed"), true, Ok(Some("store not ready, results not kept: write failed"))),
        (None, Err("read only"), true, Err("write refused")),
    ] {
        let mut ran = false;
        let outcome = save_outcome(
            reason.map(str::to_owned),
            || {
                ran = true;
                save_result.map_err(str::to_owned)
            },
            |error| (error == "read only").then(|| "write refused".to_owned()),
        );
        assert_eq!(ran, should_run, "{reason:?} {save_result:?}");
        assert_eq!(outcome, expected.map(|line| line.map(str::to_owned)).map_err(str::to_owned));
    }
}
