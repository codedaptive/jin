/// What one case checked: each check that held, as shown, and each that did not, as a failure. Every `what` says what
/// was wanted and what was seen.
#[derive(Debug, Default)]
pub struct Checks {
    failures: Vec<String>,
    shown: Vec<String>,
}

impl Checks {
    pub fn new() -> Checks {
        Checks::default()
    }

    /// Records one check: kept as shown when `ok`, as a failure when not.
    pub fn check(&mut self, ok: bool, what: &str) {
        if ok { &mut self.shown } else { &mut self.failures }.push(what.to_string());
    }

    /// True when at least one check was made and none failed: a case that checked nothing has not passed.
    pub fn passed(&self) -> bool {
        self.failures.is_empty() && !self.shown.is_empty()
    }

    /// The failures joined by "; ", or "no checks" when nothing was checked.
    pub fn why(&self) -> String {
        if self.failures.is_empty() && self.shown.is_empty() {
            return "no checks".to_string();
        }
        self.failures.join("; ")
    }

    /// The checks that held, joined by "; ".
    pub fn shown(&self) -> String {
        self.shown.join("; ")
    }
}
