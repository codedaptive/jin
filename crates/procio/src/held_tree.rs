#[derive(Default)]
pub struct HeldTree {
    #[cfg(windows)]
    pub(crate) job: Option<crate::windows::job::Job>,
}
