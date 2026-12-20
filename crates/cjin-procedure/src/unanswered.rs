use cjin_store::Receipt;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Unanswered {
    NoReceipt,
    Partial(String),
}

impl Unanswered {
    pub(crate) fn reason(&self, id: &str, level: &str) -> String {
        match self {
            Self::NoReceipt => format!("no receipt answers {id} {level}: it has none"),
            Self::Partial(receipt) => format!("no receipt answers {id} {level}: its newest, {}, is partial", &receipt[..12]),
        }
    }
}

pub(crate) fn unanswered(newest: Option<&Receipt>) -> Option<Unanswered> {
    match newest {
        None => Some(Unanswered::NoReceipt),
        Some(receipt) if !receipt.complete => Some(Unanswered::Partial(receipt.id())),
        Some(_) => None,
    }
}
