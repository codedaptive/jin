//! Every active trace receives the same record, even if one of the writes fails.

use crate::config::Config;
use crate::record_bytes::record_bytes;

/// Writes each record with a single append so concurrent writers cannot interleave fields.
pub(crate) fn write_record(config: &Config, kind: u8, fields: &[&[u8]]) {
    let bytes = record_bytes(kind, fields);
    for report in &config.reports {
        report.append(&bytes);
    }
}
