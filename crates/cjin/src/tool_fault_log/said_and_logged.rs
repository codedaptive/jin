use super::{flush_faults, meet_said, FAULTS_MET};
use crate::call_elapsed::call_elapsed;

pub(crate) fn said_and_logged(text: &str) -> Option<String> {
    meet_said(&FAULTS_MET, text, call_elapsed());
    flush_faults(call_elapsed())
}
