use crate::Report;

impl Report {
    pub fn shown_findings(&self) -> impl Iterator<Item = &String> {
        let ending = self.unkept_is_ending();
        let last = self.findings.len();
        (0..=last).flat_map(move |slot| {
            let held = self.held_endings.iter().filter(move |(at, _)| (*at).min(last) == slot).map(|(_, line)| line);
            held.chain(self.findings.get(slot).filter(move |line| Some(line.as_str()) != ending))
        })
    }
}
