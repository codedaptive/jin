use std::time::Instant;

pub(crate) fn bound_cut(bound: Option<Instant>, own_end: Option<Instant>) -> bool {
    match own_end {
        Some(own) => cjin_runner::past_bound(own, bound),
        None => bound.is_some(),
    }
}
