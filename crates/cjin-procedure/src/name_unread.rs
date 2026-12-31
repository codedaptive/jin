use crate::unread::Unread;
use crate::unread_line::unread_line;
use cjin_discovery::MissingStore;
use cjin_report::Report;

pub(crate) fn name_unread(unread: &[Unread], missing: &MissingStore, report: &mut Report) {
    for record in unread.iter().take_while(|_| !missing.unusable()) {
        report.add_finding(unread_line(record));
    }
}
