//! reproduce_events: the events a `ccjin reproduce` call gives MOOT-aware mode (spec s16, "What a call files").
use super::{check_events, MootEvent};
use crate::report::{verdict_word, ReproduceReport, Verdict};
use receipts::{Number, Repeated};

/// The second run's check events (`check_events`), then, when it did not reproduce and was not refused (`cannot`),
/// one event `did not reproduce: <parts joined "; ">`. For a receipt: `receipt <id> was <its verdict>, the rerun
/// <the rerun's verdict>` when the receipt's verdict is known, then each number past the tolerance as `<name> was
/// <value> <unit>, the rerun printed <value> <unit>` (or `none`). For a claim: `claim <name>=<value>, the run printed
/// <value> <unit>` (or `none`), the run's number being the past entry of the claim's name.
pub fn reproduce_events(r: &ReproduceReport) -> Vec<MootEvent> {
    let mut events = check_events(&r.check);
    if r.agreed || r.cannot.is_some() {
        return events;
    }
    let parts: Vec<String> = match &r.repeats {
        Repeated::Receipt(id) => r
            .first_verdict
            .map(|first| {
                let (first, rerun) = (verdict_word(Verdict::Receipt(first)), verdict_word(r.check.verdict));
                format!("receipt {id} was {first}, the rerun {rerun}")
            })
            .into_iter()
            .chain(r.past.iter().map(|p| {
                format!("{} was {}, the rerun printed {}", p.first.name, amount(&p.first), printed(p.second.as_ref()))
            }))
            .collect(),
        Repeated::Claim(claim) => {
            let second = r.past.iter().find(|p| p.first.name == claim.name).and_then(|p| p.second.as_ref());
            vec![format!("claim {}={}, the run printed {}", claim.name, claim.value, printed(second))]
        }
    };
    let what = format!("did not reproduce: {}", parts.join("; "));
    events.push(MootEvent { check: r.check.id.clone(), level: r.check.level.clone(), what });
    events
}

/// `<value> <unit>`, or the value alone when the unit is empty; `none` for no number.
fn printed(number: Option<&Number>) -> String {
    number.map_or("none".to_owned(), amount)
}

fn amount(number: &Number) -> String {
    if number.unit.is_empty() {
        return format!("{}", number.value);
    }
    format!("{} {}", number.value, number.unit)
}
