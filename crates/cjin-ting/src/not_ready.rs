use crate::{NotYetWhy, StopKind};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NotReady {
    Missing,
    TooOld(String),
    NoIndex,
    Incomplete(String),
    Stale(String),
    NotYet(NotYetWhy),
    Silent(u64),
    NotAsked,
    Stopped(StopKind, String, Option<String>),
    Failed(String),
    CutShort(String),
    PlainText(String),
}

impl fmt::Display for NotReady {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("Ting is not installed: put ccting on PATH or set CJIN_CCTING to its path"),
            Self::TooOld(v) => write!(f, "Ting {v} is too old: Jin needs Ting 1.0.1 or later"),
            Self::NoIndex => f.write_str("Ting has no index of this folder: run ccting init"),
            Self::Incomplete(s) => write!(f, "Ting's index is incomplete: {s}"),
            Self::Stale(s) => write!(f, "Ting's index is stale: {s}"),
            Self::NotYet(NotYetWhy::Building) => f.write_str("Ting is still building its index"),
            Self::NotYet(NotYetWhy::Queued(n)) => write!(f, "Ting has the index queued at place {n}"),
            Self::NotYet(NotYetWhy::Silent(n)) => write!(f, "Ting did not answer within {n} s"),
            Self::Silent(n) => write!(f, "Ting did not answer within {n} s"),
            Self::NotAsked => f.write_str("the Ting wait ended before Jin could ask again"),
            Self::Stopped(_, text, _) => write!(f, "Ting was stopped: {text}"),
            Self::Failed(s) => write!(f, "Ting failed: {s}"),
            Self::CutShort(s) => write!(f, "Ting cut its answer short: {s}"),
            Self::PlainText(s) => write!(f, "Ting answered plain text where JSON was asked: {s}"),
        }
    }
}
