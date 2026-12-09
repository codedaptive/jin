use std::path::Path;

use super::publish_receipt_on_platform::publish_receipt_on_platform;

pub(crate) fn publish_receipt(repo: &Path, check_text: &str, verdict: receipts::Verdict, missing: &[&str]) -> String {
    publish_receipt_on_platform(repo, check_text, verdict, missing, &receipts::current_platform())
}
