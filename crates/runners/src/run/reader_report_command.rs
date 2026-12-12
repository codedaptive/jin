use super::reader::Reader;

pub(crate) type ReportCommand = fn(&[String]) -> Vec<String>;

impl Reader {
    pub(crate) fn report_command(self) -> Option<ReportCommand> {
        match self {
            Reader::Pytest => Some(|run| crate::pytest::durations_command(&crate::pytest::report_command(run))),
            Reader::Go => Some(crate::go::report_command),
            Reader::Vitest => Some(crate::vitest::report_command),
            Reader::Cargo | Reader::Junit | Reader::Swift | Reader::Command => None,
        }
    }
}
