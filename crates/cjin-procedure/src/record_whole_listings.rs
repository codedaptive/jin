use crate::cases::Listed;
use crate::whole_listings::whole_listings;
use cjin_discovery::Refused;
use std::collections::BTreeMap;

pub(crate) fn record_whole_listings(listed: &mut BTreeMap<String, Vec<Listed>>, refused: &Refused) {
    for source in whole_listings(refused) {
        listed.entry(source).or_default();
    }
}
