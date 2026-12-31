use cjin_rows::Row;

pub struct SavedRun<'a> {
    pub test: &'a str,
    pub key: &'a str,
    pub rows: &'a [Row],
    pub duration_ms: Option<i64>,
    pub platform: &'a str,
    pub outcome: &'a str,
    pub reason: Option<cjin_rows::Reason>,
    pub output: &'a str,
    pub caller: &'a str,
    pub group: Option<(&'a str, &'a str, &'a [Row])>,
}
