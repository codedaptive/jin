impl super::Ended {
    pub(super) fn tail(&self) -> String {
        let text = format!("{}\n{}", self.stdout, self.stderr);
        let mut tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
        tail.reverse();
        tail.join("\n")
    }
}
