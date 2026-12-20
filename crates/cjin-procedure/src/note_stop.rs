use crate::cause_line::cause_line;
use crate::push_once::push_once;

pub(crate) fn note_stop(not_run: &mut Vec<String>, text: &str) {
    push_once(not_run, cause_line(text).to_owned());
}
