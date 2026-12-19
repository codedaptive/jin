use cjin_report::Answer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgetPlan {
    pub clear: Vec<String>,
    pub holding: Option<Answer>,
    pub unreadable: Vec<String>,
}
