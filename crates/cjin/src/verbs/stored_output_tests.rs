// codechi:test zut
use super::stored_output::stored_output;
use cjin_store::Unusable;

#[test]
fn stored_output_names_the_result_whose_output_cannot_be_read() {
    let unusable = format!("4:reading: {}", Unusable::new("locked"));
    let cut = "a".repeat(32768) + "\n[jin: 7 characters cut]\n" + &"b".repeat(32768);
    let short = &cut[..cut.len() - 1];
    for (found, expected) in [
        (Ok(Some(cut.clone())), Ok(format!("{cut}\nthe stored output of result 18f2c3a0b1c2d3e4-f04a-0 was cut: 7 characters from its middle are not kept.\n"))),
        (Ok(Some(short.to_string())), Ok(format!("{short}\n"))),
        (Err("output_for: the observation has no output row".to_string()),
            Err("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read (output_for: the observation has no output row).".to_string())),
        (Err(unusable.clone()), Err(unusable.clone())),
    ] {
        assert_eq!(stored_output("18f2c3a0b1c2d3e4-f04a-0", found.clone()), expected, "{found:?}");
    }
}
