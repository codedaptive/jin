use super::binary_header::binary_header;
use super::libtest_section::LibtestSection;
use crate::text::RunLog;
use crate::TestOutcome;

#[derive(Default)]
struct Section {
    summary: Option<(u64, u64)>,
    read: (u64, u64),
    read_failed: Vec<String>,
    unread: Vec<String>,
    per_test_line: bool,
}

pub(crate) fn unread_results(log: &RunLog<'_>) -> Option<String> {
    let mut sections = vec![(String::new(), Section::default())];
    let mut current = 0;
    let mut stretch = LibtestSection::default();
    for (at, line) in log.plain_lines().enumerate() {
        if let Some(header) = binary_header(&line) {
            fold(&mut sections[current].1, stretch);
            stretch = LibtestSection::default();
            current = section_index(&mut sections, header);
            continue;
        }
        if let Some((name, outcome, _)) = stretch.read(&line, at) {
            let section = &mut sections[current].1;
            section.per_test_line = true;
            if outcome == TestOutcome::Failed {
                section.read_failed.push(name);
            }
        }
    }
    fold(&mut sections[current].1, stretch);
    let gaps: Vec<String> = sections.iter().filter_map(|(name, section)| gap(name, section)).collect();
    (!gaps.is_empty()).then(|| format!("results that could not be read: {}", gaps.join("; ")))
}

fn section_index(sections: &mut Vec<(String, Section)>, name: String) -> usize {
    sections.iter().position(|(seen, _)| *seen == name).unwrap_or_else(|| {
        sections.push((name, Section::default()));
        sections.len() - 1
    })
}

fn fold(section: &mut Section, mut stretch: LibtestSection) {
    section.per_test_line |= !stretch.waiting.is_empty();
    for (name, outcome, message, _) in stretch.settle() {
        if message.is_some() {
            section.unread.push(name);
        } else if outcome == TestOutcome::Failed {
            section.read_failed.push(name);
        }
    }
    if let Some((passed, failed)) = stretch.summary {
        let counts = section.summary.get_or_insert((0, 0));
        counts.0 += passed;
        counts.1 += failed;
    }
    section.read.0 += stretch.read.0;
    section.read.1 += stretch.read.1;
}

fn gap(name: &str, section: &Section) -> Option<String> {
    if !section.per_test_line || (section.unread.is_empty() && section.summary.unwrap_or(section.read) == section.read) {
        return None;
    }
    let place = if name.is_empty() { String::new() } else { format!("{name}: ") };
    let unread = if section.unread.is_empty() {
        String::new()
    } else {
        format!(" ({} outcome not read)", section.unread.join(", "))
    };
    let Some((passed, failed)) = section.summary else {
        return Some(format!("{place}no test result counts for this binary{unread}"));
    };
    let (read_passed, read_failed) = section.read;
    let stray = if failed == 0 && !section.read_failed.is_empty() {
        format!(" ({} read as failed)", section.read_failed.join(", "))
    } else {
        String::new()
    };
    Some(format!(
        "{place}the summary counts {passed} passed and {failed} failed, the test lines {read_passed} passed and \
         {read_failed} failed{stray}{unread}"
    ))
}
