use crate::CheckDeadline;

impl CheckDeadline {
    pub fn line(&self) -> String {
        format!(
            "check-deadline: checking stored results before the first launch reached its limit at {} {} after {:.1} s: \
             {} of {} checked; checked results stand and nothing unchecked answers.",
            self.node, self.level, self.seconds_in, self.rows_checked, self.rows_to_check
        )
    }
}
