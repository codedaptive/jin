use crate::Refused;
use cjin_runner::MetFault;

pub fn went_around_in_order(refused: &Refused) -> Vec<&MetFault> {
    cjin_runner::met_in_order(&refused.went_around)
}
