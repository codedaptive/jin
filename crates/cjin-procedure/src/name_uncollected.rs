use cjin_discovery::UncollectedFile;
use cjin_report::uncollected_line;

pub(crate) fn name_uncollected(
    files: &[UncollectedFile], picked: &dyn Fn(&str) -> bool, stopped: bool, findings: &mut Vec<String>,
) -> Option<String> {
    let mut stop = None;
    for file in files {
        let line = uncollected_line(&file.root, &file.tool, &file.path, &file.output);
        if !stopped && stop.is_none() && picked(&file.path) {
            stop = Some(format!("1:{line}"));
        } else if !findings.contains(&line) {
            findings.push(line);
        }
        for stranded in &file.stranded {
            if !findings.contains(stranded) {
                findings.push(stranded.clone());
            }
        }
    }
    stop
}
