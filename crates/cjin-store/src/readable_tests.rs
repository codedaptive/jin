// codechi:test zut
use crate::{readable, Unusable};

#[test]
fn registration_and_output_decide_readability() {
    let failure = Unusable::new("failed").to_string();
    for (lost, output, expected) in [
        (false, Ok(Some("log".into())), Ok(true)),
        (false, Ok(None), Ok(true)),
        (false, Err("damage".into()), Ok(false)),
        (false, Err(failure.clone()), Err(failure.clone())),
        (true, Ok(None), Ok(false)),
        (true, Err(failure), Ok(false)),
    ] {
        assert_eq!(readable(lost, || output.clone()), expected, "{lost:?} {output:?}");
    }
    assert_eq!(readable::<String>(true, || panic!("output read")), Ok(false));
}
