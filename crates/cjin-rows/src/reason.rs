#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Reported,
    Exit(i32),
    Signal(String),
    Limit,
    Unclear,
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Reported => f.write_str("reported"),
            Self::Exit(code) => write!(f, "exit {code}"),
            Self::Signal(name) => write!(f, "signal {name}"),
            Self::Limit => f.write_str("limit"),
            Self::Unclear => f.write_str("unclear"),
        }
    }
}

#[cfg(test)]
#[path = "reason_tests.rs"]
mod tests;
