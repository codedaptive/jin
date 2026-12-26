use super::StoreCall;

impl StoreCall {
    pub(crate) fn say_once(&self, line: String) {
        if self.named.lock().unwrap_or_else(|e| e.into_inner()).insert(line.clone()) {
            (self.say)(&line);
        }
    }
}

#[cfg(test)]
#[path = "say_once_tests.rs"]
mod tests;
