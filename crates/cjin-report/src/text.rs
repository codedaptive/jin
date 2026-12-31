use crate::{set_aside_line, why_lines, CheckDeadline, Report};
use cjin_cases::bound_message;

impl Report {
    pub fn text(&self) -> String {
        let mut lines: Vec<String> =
            self.size.iter().chain(self.size.as_ref().and(self.default_base.as_ref())).cloned().collect();
        let skipped = self.skipped();
        for r in self.ran.iter().filter(|r| r.outcome != "skipped") {
            lines.push(r.line());
            lines.extend(why_lines::why_lines(r).iter().flat_map(|why| why.lines()).map(|l| format!("    {l}")));
            if r.outcome != "pass" {
                lines.extend(bound_message(r.output.trim()).lines().map(|l| format!("    {l}")));
            }
        }
        if !skipped.is_empty() {
            lines.push(format!("skipped {}: {}", skipped.len(), skipped.join(", ")));
        }
        lines.extend(self.receipts.iter().map(|line| format!("held {line}")));
        for (c, a) in &self.answered {
            a.append_text(c, &mut lines);
        }
        lines.extend(self.planned.iter().map(|line| {
            let said = line.split_once(": ").map_or("", |(_, said)| said);
            let known = !["no test", "not yet known", "its tests cannot be known"].iter().any(|word| said.starts_with(word));
            format!("{} {line}", if known { "would run" } else { "plan" })
        }));
        lines.extend(self.pending.iter().map(|(case, why)| {
            format!("not run {} ({})", case.id, cjin_cases::shown_reasons(why).join(", "))
        }));
        for (name, path) in &self.left_out {
            let last = self.last_results.get(name).map_or_else(String::new, |result| format!("; last result: {result}"));
            lines.push(format!("left out {name}: this folder does not hold {path}{last}"));
        }
        lines.extend(self.not_run.iter().map(|line| format!("not run: {line}")));
        lines.extend(self.set_aside.iter().map(|(old, new)| set_aside_line(old, new)));
        if let Some(refusal) = self.shown_refusal() {
            lines.push(format!("refused: {refusal}"));
        }
        lines.extend(self.shown_findings().map(|f| format!("finding: {f}")));
        lines.extend(self.feedback.iter().map(|f| f.text()));
        lines.extend(self.check_deadline.iter().map(CheckDeadline::line));
        lines.extend(self.tail(self.summary(skipped.len())));
        lines.join("\n")
    }

    fn summary(&self, skipped: usize) -> String {
        let wide = self.wide.as_ref().map_or_else(String::new, |wide| format!("{wide}. "));
        if self.plan {
            let size = if self.size.is_some() { "how many tests would run is the size line's to say" } else { "nothing would run" };
            return format!("plan: nothing was listed, run or written; {size}. {wide}exit {}", self.exit);
        }
        let total = if self.total_unknown { "how many tests there are is not yet known".to_string() } else { format!("{} tests", self.inventory) };
        let by_receipt = if self.held > 0 { format!(" ({} by receipt)", self.held) } else { String::new() };
        let omitted = match self.left_out.len() {
            0 => String::new(),
            n => format!(", {n} left out"),
        };
        format!("{total}: {} answered{by_receipt}, {} ran, {} remaining{omitted}. {wide}exit {}",
            self.answered.len() + self.held, self.ran.len() - skipped, self.remaining, self.exit)
    }
}
