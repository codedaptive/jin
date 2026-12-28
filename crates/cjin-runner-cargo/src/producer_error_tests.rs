// codechi:test zut
use super::ProducerError;

#[test]
fn display_and_conversion_preserve_the_reason() {
    let met = cjin_runner::MetFault::new("cargo", "cargo metadata", "missing", "tool-missing", std::time::Instant::now());
    assert_eq!(ProducerError::from(cjin_runner::StepFault::Tool(met.clone())), ProducerError::Tool(met));
    for (error, text) in [
        (ProducerError::DepInfoGone("missing program.d".into()), "missing program.d"),
        (ProducerError::Other("changed reads".into()), "changed reads"),
    ] {
        assert_eq!(error.to_string(), text);
        assert_eq!(ProducerError::from(text.to_owned()), ProducerError::Other(text.into()));
    }
}
