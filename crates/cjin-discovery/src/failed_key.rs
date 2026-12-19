use crate::FAILED;
use cjin_rows::{registration_key, Row};

pub(crate) fn failed_key(reads: &[Row], message: &str) -> String {
    format!("{FAILED}{}\n{message}", registration_key(reads))
}
