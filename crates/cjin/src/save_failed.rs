use crate::prove::STORE_NOT_READY;
use cjin_cases::ToolFault;

pub(crate) fn save_failed(error: &str) -> bool {
    let detail = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error, |(_, detail)| detail);
    detail.starts_with(STORE_NOT_READY) && ToolFault::from_text(error).is_some_and(|fault| fault.reason == "store-not-ready")
}
