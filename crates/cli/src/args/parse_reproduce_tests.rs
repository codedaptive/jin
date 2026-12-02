use super::parse_reproduce::parse_reproduce;
use super::{ClaimArg, ReproduceArgs, UsageError};

fn of_receipt(id: &str, tolerance: Option<f64>, json: bool) -> Result<ReproduceArgs, UsageError> {
    Ok(ReproduceArgs { receipt: Some(id.to_string()), tolerance, json, ..ReproduceArgs::default() })
}

fn of_receipt_at(id: &str, at: &str, json: bool) -> Result<ReproduceArgs, UsageError> {
    Ok(ReproduceArgs { receipt: Some(id.to_string()), at: Some(at.to_string()), json, ..ReproduceArgs::default() })
}

const FORMS: &str =
    "ccjin reproduce <receipt> [--at <commit>], or ccjin reproduce --check <id> --at <commit> --claim <name>=<value>";

fn of_claim(tolerance: Option<f64>, json: bool) -> Result<ReproduceArgs, UsageError> {
    Ok(ReproduceArgs {
        check: Some("speed".to_string()),
        at: Some("HEAD".to_string()),
        claim: Some(ClaimArg { name: "speed".to_string(), value: 100.0, unit: None }),
        tolerance,
        json,
        ..ReproduceArgs::default()
    })
}

fn refused() -> Result<ReproduceArgs, UsageError> {
    Err(UsageError {
        what: "ccjin reproduce needs a receipt id, with --at <commit> if wanted, or --check <id> --at <commit> --claim \
               <name>=<value>"
            .to_string(),
        fix: FORMS.to_string(),
    })
}

fn needs_a_value(option: &str) -> Result<ReproduceArgs, UsageError> {
    Err(UsageError {
        what: format!("{option} needs a value"),
        fix: FORMS.to_string(),
    })
}

#[test]
fn parse_reproduce_takes_a_receipt_or_a_claim() {
    let claim_form = ["--check", "speed", "--at", "HEAD", "--claim", "speed=100"];
    let rows: Vec<(Vec<&str>, Result<ReproduceArgs, UsageError>)> = vec![
        (vec!["8b21d04c"], of_receipt("8b21d04c", None, false)),
        (vec!["8b21d04c", "--tolerance", "60%"], of_receipt("8b21d04c", Some(0.6), false)),
        (vec!["--json", "--tolerance=60%", "8b21d04c"], of_receipt("8b21d04c", Some(0.6), true)),
        (vec!["8b21d04c", "--at", "c0ffee12"], of_receipt_at("8b21d04c", "c0ffee12", false)),
        (vec!["--at=c0ffee12", "8b21d04c", "--json"], of_receipt_at("8b21d04c", "c0ffee12", true)),
        (claim_form.to_vec(), of_claim(None, false)),
        ([&claim_form[..], &["--json"]].concat(), of_claim(None, true)),
        (vec!["--check=speed", "--at=HEAD", "--claim=speed=100", "--tolerance", "60%"], of_claim(Some(0.6), false)),
        (vec![], refused()),
        (vec!["--json"], refused()),
        (vec!["8b21d04c", "--claim", "speed=100"], refused()),
        (vec!["8b21d04c", "--at", "HEAD", "--claim", "speed=100"], refused()),
        (vec!["--check", "speed", "--claim", "speed=100"], refused()),
        (vec!["8b21d04c", "c0ffee12"], refused()),
        (vec!["--check", "--at", "HEAD", "--claim", "speed=100"], needs_a_value("--check")),
        (vec!["8b21d04c", "--at", "--json"], needs_a_value("--at")),
        (vec!["--check", "--json"], needs_a_value("--check")),
        (vec!["8b21d04c", "--level", "x"], Err(UsageError {
            what: "unknown option --level for ccjin reproduce".to_string(),
            fix: "ccjin help".to_string(),
        })),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        assert_eq!(parse_reproduce(&words), expected, "words: {words:?}");
    }
}
