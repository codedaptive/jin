use crate::answer_of::answer_of;
use crate::forget_plan::ForgetPlan;
use cjin_report::Answer;
use cjin_store::{Counted, Observation};
use std::collections::HashMap;

fn clearable(answer: &Answer) -> bool {
    matches!(answer.outcome.as_str(), "error" | "disputed")
}

pub fn judge_forget(
    test: &str,
    observations: &HashMap<(String, String), Vec<Observation>>,
    holding: &[String],
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<ForgetPlan, String> {
    let mut clear = Vec::new();
    let mut unreadable = Vec::new();
    let mut pool = Vec::new();
    let mut held = Vec::new();
    for ((t, key), rows) in observations {
        if t != test {
            continue;
        }
        match cjin_store::counted(rows, output)? {
            Counted::Missing(_, ids) => unreadable.extend(ids),
            Counted::Kept(results, ids) => {
                unreadable.extend(ids);
                if answer_of(&results).as_ref().is_some_and(clearable) || results.iter().any(|r| r.outcome == "error") {
                    clear.push(key.clone());
                }
                if !results.is_empty() && holding.contains(key) {
                    pool.extend(results);
                    held.push(key.clone());
                }
            }
        }
    }
    let holding = answer_of(&pool);
    if holding.as_ref().is_some_and(clearable) {
        clear.extend(held);
    }
    clear.sort();
    clear.dedup();
    unreadable.sort();
    unreadable.dedup();
    Ok(ForgetPlan { clear, holding, unreadable })
}

#[cfg(test)]
#[path = "judge_forget_tests.rs"]
mod tests;
