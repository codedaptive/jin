use super::Size;

impl Size {
    pub(super) fn line(&self, plan: bool) -> String {
        let verb = if plan { "would run" } else { "runs" };
        let count = |n: usize| if n == 1 { "1 test".to_string() } else { format!("{n} tests") };
        if self.tests == 0 && self.unknown.is_empty() {
            return match self.answered {
                0 => format!("size: this proof {verb} no test."),
                all => format!("size: this proof counts {}{}; it runs none.", count(all), self.others()),
            };
        }
        let tests = count(self.tests);
        let time = match (self.tests - self.without, self.without) {
            (0, _) => "how long they take is not yet known: none has a stored duration".to_string(),
            (_, 0) => format!("about {} by their stored durations", time(self.ms)),
            (_, n) => format!("about {} by the stored durations of {} of them; how long the other {n} take is not yet known",
                time(self.ms), self.tests - n),
        };
        let mut line = if !self.unknown.is_empty() {
            let mut names: Vec<&str> = self.unknown.iter().map(String::as_str).collect();
            let more = cjin_cases::and_more(&names, 5).map_or_else(String::new, |m| format!(" {m}"));
            names.truncate(5);
            let why = if plan {
                format!("no current stored listing covers the tests of {} files or nodes ({}{more}), as --plan lists and builds \
                    nothing", self.unknown.len(), names.join(", "))
            } else {
                format!("the tests of {} listings are not counted ({}{more})", self.unknown.len(), names.join(", "))
            };
            let counted = if self.tests == 0 { String::new() } else { format!("; the listings name {tests} more, {time}") };
            let others = if self.answered == 0 { String::new() } else { format!("; besides, {}{}", count(self.answered), self.others()) };
            format!("size: how many tests this proof {verb} is not yet known: {why}{counted}{others}")
        } else if self.answered == 0 {
            format!("size: this proof {verb} {tests}, {time}")
        } else {
            format!("size: this proof counts {}{}, and {tests} to run, {time}", count(self.tests + self.answered), self.others())
        };
        let mut by_file: Vec<(&String, &usize)> = self.by_file.iter().collect();
        by_file.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        if !by_file.is_empty() {
            let top: Vec<String> = by_file.iter().take(10).map(|(f, n)| format!("{f} ({n})")).collect();
            line.push_str(&format!("; the changed files that selected the most: {}", top.join(", ")));
        }
        line.push('.');
        line
    }

    fn others(&self) -> String {
        format!(": {} answered (by stored results, receipts, or left alone)", self.answered)
    }
}

fn time(ms: i64) -> String {
    if ms < 60_000 { format!("{} s", (ms + 999) / 1000) } else { format!("{:.1} min", ms as f64 / 60_000.0) }
}
