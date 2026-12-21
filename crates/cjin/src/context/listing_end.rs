use cjin_cases::JinConfig;
use std::time::Instant;

pub(crate) fn listing_end(config: &JinConfig) -> Instant {
    Instant::now() + config.limits.build
}
