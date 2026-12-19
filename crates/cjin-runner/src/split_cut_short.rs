use cjin_ting::{NotReady, TingError};
use std::collections::{BTreeMap, BTreeSet};

pub fn split_cut_short<T, F>(
    names: &[String],
    ask: &mut F,
) -> Result<(BTreeMap<String, T>, BTreeSet<String>), TingError>
where
    F: FnMut(&[String]) -> Result<BTreeMap<String, T>, TingError>,
{
    match ask(names) {
        Ok(answer) => return Ok((answer, BTreeSet::new())),
        Err(TingError::NotReady(NotReady::CutShort(_))) => {}
        Err(error) => return Err(error),
    }
    if names.len() <= 1 {
        return Ok((BTreeMap::new(), names.iter().cloned().collect()));
    }
    let (left, right) = names.split_at(names.len() / 2);
    let (mut answers, mut cut) = split_cut_short(left, ask)?;
    let (right_answers, right_cut) = split_cut_short(right, ask)?;
    answers.extend(right_answers);
    cut.extend(right_cut);
    Ok((answers, cut))
}
