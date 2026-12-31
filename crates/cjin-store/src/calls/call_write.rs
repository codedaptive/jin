use crate::CallStart;

#[derive(Debug, PartialEq, Eq)]
pub enum CallWrite<'a> {
    Nothing,
    Open(&'a CallStart),
    Renew(&'a CallStart, i64),
}
