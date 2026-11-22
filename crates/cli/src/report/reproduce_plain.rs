//! reproduce_plain: the plain answer of `tn reproduce` (spec s14).
use super::{check_lines, ReproduceReport};
use receipts::{Number, Repeated};

/// The second run's check lines, then `  past the tolerance: <name> <first> then <second>` for each number past the
/// tolerance (`then not printed` when the second run printed none), then `  receipt not kept: <reason>` when its
/// receipt was not written, then `  cannot reproduce: <reason>` when it cannot, then the outcome against the receipt
/// or the claim (with the tolerance as a percentage, `percent`, unless it cannot), then `next: <next>`.
pub fn reproduce_plain(r: &ReproduceReport, next: &str) -> String {
    let mut lines = check_lines(&r.check, "reproduce", r.check.id.len());
    for p in &r.past {
        let second = p.second.as_ref().map_or("not printed".to_string(), value_text);
        lines.push(format!("  past the tolerance: {} {} then {second}", p.first.name, value_text(&p.first)));
    }
    if let Some(reason) = &r.unkept {
        lines.push(format!("  receipt not kept: {reason}"));
    }
    let target = match &r.repeats {
        Repeated::Receipt(id) => format!("receipt {id}"),
        Repeated::Claim(n) => format!("the claim {}={}", n.name, value_text(n)),
    };
    let within = percent(r.tolerance);
    match (&r.cannot, r.agreed) {
        (Some(reason), _) => {
            lines.push(format!("  cannot reproduce: {reason}"));
            lines.push(format!("cannot reproduce {target} from its commit"));
        }
        (None, true) => lines.push(format!("reproduced {target} within {within}%")),
        (None, false) => lines.push(format!("did not reproduce {target} within {within}%")),
    }
    lines.push(format!("next: {next}"));
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// The fraction `t` as a percentage as a person writes it: 0.07 is `7`, not the `7.000000000000001` that
/// `t * 100.0` gives in f64. Rounding to 9 decimal places drops that error and keeps a percentage written with up
/// to 9 decimals.
fn percent(t: f64) -> f64 {
    (t * 100.0 * 1e9).round() / 1e9
}

/// `<value> <unit>`, or the value alone when the unit is empty.
fn value_text(n: &Number) -> String {
    match n.unit.as_str() {
        "" => n.value.to_string(),
        unit => format!("{} {unit}", n.value),
    }
}
