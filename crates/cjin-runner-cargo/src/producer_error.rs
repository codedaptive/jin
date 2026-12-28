use std::fmt;
use cjin_runner::RunFault;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ProducerError {
    DepInfoGone(String),
    Other(String),
    Stopped(RunFault),
    Tool(cjin_runner::MetFault),
}

impl From<RunFault> for ProducerError {
    fn from(error: RunFault) -> Self {
        match error {
            RunFault::Failed(message) => Self::Other(message),
            stop => Self::Stopped(stop),
        }
    }
}

impl From<cjin_runner::StepFault> for ProducerError {
    fn from(error: cjin_runner::StepFault) -> Self {
        match error {
            cjin_runner::StepFault::Run(run) => run.into(),
            cjin_runner::StepFault::Tool(met) => Self::Tool(met),
        }
    }
}

impl From<String> for ProducerError {
    fn from(reason: String) -> Self {
        Self::Other(reason)
    }
}

impl fmt::Display for ProducerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stopped(stop) => f.write_str(stop.message()),
            Self::Tool(met) => f.write_str(&met.cause),
            Self::DepInfoGone(reason) | Self::Other(reason) => f.write_str(reason),
        }
    }
}

#[cfg(test)]
#[path = "producer_error_tests.rs"]
mod tests;
