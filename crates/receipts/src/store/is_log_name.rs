use super::is_receipt_id;

/// Whether `name` is `<id>.log` with `id` a receipt id's form: the log names `publish` and `publish_log_path` write. Only the logs Jin
/// writes are swept (spec s7, evidence outlives cleanup).
pub(super) fn is_log_name(name: &str) -> bool {
    name.strip_suffix(".log").is_some_and(is_receipt_id)
}
