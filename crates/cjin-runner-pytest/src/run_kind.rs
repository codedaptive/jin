use cjin_runner::StopKind;

pub(crate) fn run_kind(cut: Option<StopKind>, ended: Option<StopKind>, marker: Option<&str>) -> Option<StopKind> {
    cut.or(ended.filter(|_| marker == Some("early")))
}

#[cfg(test)]
#[path = "run_kind_tests.rs"]
mod tests;
