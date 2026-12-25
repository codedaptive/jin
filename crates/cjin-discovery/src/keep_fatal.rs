use crate::Refused;

impl Refused {
    pub(crate) fn keep_fatal(&mut self, cause: String) {
        if cause.starts_with("1:") && !self.fatal.as_ref().is_some_and(|kept| kept.starts_with("1:")) {
            self.fatal = Some(cause);
        } else {
            self.fatal.get_or_insert(cause);
        }
    }
}
