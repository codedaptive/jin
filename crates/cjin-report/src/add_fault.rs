use super::Report;
use cjin_cases::ToolFault;

impl Report {
    pub fn add_fault(&mut self, fault: ToolFault) {
        let Some(prior) = self.faults.iter_mut().find(|prior| prior.reason == fault.reason) else {
            self.faults.push(fault);
            return;
        };
        append_distinct(&mut prior.paths, fault.paths);
        append_distinct(&mut prior.commands, fault.commands);
    }
}

fn append_distinct(values: &mut Vec<String>, incoming: Vec<String>) {
    for value in incoming {
        if !values.contains(&value) {
            values.push(value);
        }
    }
}
