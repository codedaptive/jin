use super::FaultMet;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_BYTES: usize = 2048;
const FIELD_BYTES: usize = 256;
const QUOTES: usize = 2;

pub(crate) fn fault_line(fault: &FaultMet, call_start: SystemTime, version: &str, folder: &str) -> String {
    let start = format!(
        "{{\"time\": \"{}\", \"tool\": \"{}\", \"version\": \"{}\", \"reason\": \"{}\", \"folder\": \"",
        utc(call_start + fault.met), field(fault.tool), field(version), field(&fault.reason),
    );
    let tenths = fault.met.as_millis() / 6000;
    let end = format!("\", \"minutes_lost\": {}.{}}}\n", tenths / 10, tenths % 10);
    let mut kept = fitting(folder.chars().rev(), MAX_BYTES - start.len() - end.len());
    kept.reverse();
    format!("{start}{}{end}", kept.concat())
}

fn field(value: &str) -> String {
    fitting(value.chars(), FIELD_BYTES - QUOTES).concat()
}

fn fitting(chars: impl Iterator<Item = char>, room: usize) -> Vec<String> {
    let mut used = 0;
    chars.map(escaped).take_while(|piece| {
        used += piece.len();
        used <= room
    }).collect()
}

fn escaped(c: char) -> String {
    match c {
        '"' => "\\\"".into(),
        '\\' => "\\\\".into(),
        '\n' => "\\n".into(),
        '\r' => "\\r".into(),
        '\t' => "\\t".into(),
        '\u{8}' => "\\b".into(),
        '\u{c}' => "\\f".into(),
        ' '..='~' => c.into(),
        _ => c.encode_utf16(&mut [0; 2]).iter().map(|unit| format!("\\u{unit:04x}")).collect(),
    }
}

fn utc(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let (year, month, day) = civil_date(seconds / 86_400);
    let of_day = seconds % 86_400;
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", of_day / 3600, of_day / 60 % 60, of_day % 60)
}

fn civil_date(days_since_1970: u64) -> (u64, u64, u64) {
    let days = days_since_1970 + 719_468;
    let of_era = days % 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 { from_march + 3 } else { from_march - 9 };
    (days / 146_097 * 400 + year_of_era + u64::from(month <= 2), month, day)
}
