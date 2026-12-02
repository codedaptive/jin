use super::claim_value::claim_value;
use super::{ClaimArg, UsageError};

fn claim(name: &str, value: f64, unit: Option<&str>) -> Result<ClaimArg, UsageError> {
    Ok(ClaimArg { name: name.to_string(), value, unit: unit.map(str::to_string) })
}

fn refused(text: &str) -> Result<ClaimArg, UsageError> {
    Err(UsageError {
        what: format!("--claim takes <name>=<value>, not {text}"),
        fix: "ccjin reproduce --check <id> --at <commit> --claim <name>=<value>".to_string(),
    })
}

#[test]
fn claim_value_reads_the_line_a_measure_prints() {
    let rows = [
        ("speed=100", claim("speed", 100.0, None)),
        ("speed=52 ops", claim("speed", 52.0, Some("ops"))),
        ("speed=1.5e3", claim("speed", 1500.0, None)),
        ("  speed=52  ops/s  ", claim("speed", 52.0, Some("ops/s"))),
        ("speed", refused("speed")),
        ("=5", refused("=5")),
        ("speed=fast", refused("speed=fast")),
        ("speed=inf", refused("speed=inf")),
        ("sp eed=5", refused("sp eed=5")),
    ];
    for (text, expected) in rows {
        assert_eq!(claim_value(text), expected, "{text:?}");
    }
}
