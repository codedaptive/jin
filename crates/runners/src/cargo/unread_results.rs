use super::binary_header::binary_header;
use super::libtest_line::libtest_line;
use super::libtest_summary::libtest_summary;
use crate::text::strip_colour;
use crate::TestOutcome;

/// What one section of the output says about its libtest results.
#[derive(Default)]
struct Section {
    /// The passed and failed counts of every `test result:` line in it, summed; None when it has none.
    summary: Option<(u64, u64)>,
    /// The passed and failed results `libtest_line` read in it.
    read: (u64, u64),
    /// The names of the tests `libtest_line` read as failed in it, in the order read.
    read_failed: Vec<String>,
    /// Whether it has a libtest per-test line: a result, or a test's start line waiting for its status.
    per_test_line: bool,
}

/// The gaps between what libtest's summary counts and the per-test results read, in `output` colour stripped,
/// or None when there is none; `cargo_verdict` decides what a gap does to the run (spec s10). The output is split
/// into sections by `binary_header`, the lines before any header being a section of their own, and each is read
/// with `libtest_line` and a pending test that a header or a summary line ends, as `read_tests` reads it outside
/// nextest's retry blocks; here the retry blocks are read too. A section is
/// compared when it has a summary and at least one per-test line; `cargo test -q` prints no per-test line and
/// names no test, so its sections are not. Only libtest lines are counted, not nextest status lines: a nextest
/// `--- STDOUT: ---` block, or a retry's `--- TRY <n> STDOUT: ---` block, opens its binary's section, and the
/// libtest line and summary each block holds agree, so a binary's blocks summed agree too. Each
/// section that disagrees gives `<section>: the summary counts P passed and F failed, the test lines p passed and
/// f failed`, without `<section>: ` for the lines before any header, followed, when its summaries count 0 failed
/// and tests were read as failed, by ` (<name>, <name> read as failed)` in the order read; the gaps, in the order
/// their sections are first seen, are joined by `; ` after `results that could not be read: `.
pub(crate) fn unread_results(output: &str) -> Option<String> {
    let plain = strip_colour(output);
    let mut sections: Vec<(String, Section)> = vec![(String::new(), Section::default())];
    let mut current = 0;
    let mut pending = None;
    for line in plain.lines() {
        if let Some(header) = binary_header(line) {
            current = section_index(&mut sections, header);
            pending = None;
            continue;
        }
        let section = &mut sections[current].1;
        if let Some((passed, failed)) = libtest_summary(line) {
            let (summed_passed, summed_failed) = section.summary.unwrap_or_default();
            section.summary = Some((summed_passed + passed, summed_failed + failed));
            pending = None;
            continue;
        }
        let read = libtest_line(line, &mut pending);
        match &read {
            Some((_, TestOutcome::Passed)) => section.read.0 += 1,
            Some((name, TestOutcome::Failed)) => {
                section.read.1 += 1;
                section.read_failed.push(name.clone());
            }
            _ => {}
        }
        section.per_test_line |= read.is_some() || pending.is_some();
    }
    let gaps: Vec<String> = sections.iter().filter_map(|(name, section)| gap(name, section)).collect();
    (!gaps.is_empty()).then(|| format!("results that could not be read: {}", gaps.join("; ")))
}

/// The index of the section named `name`, added at the end when it is first seen.
fn section_index(sections: &mut Vec<(String, Section)>, name: String) -> usize {
    sections.iter().position(|(seen, _)| *seen == name).unwrap_or_else(|| {
        sections.push((name, Section::default()));
        sections.len() - 1
    })
}

/// One section's gap, or None when it is not compared or its summary and its read results agree.
fn gap(name: &str, section: &Section) -> Option<String> {
    let (passed, failed) = section.summary.filter(|_| section.per_test_line)?;
    let (read_passed, read_failed) = section.read;
    if (passed, failed) == (read_passed, read_failed) {
        return None;
    }
    let place = if name.is_empty() { String::new() } else { format!("{name}: ") };
    let stray = if failed == 0 && !section.read_failed.is_empty() {
        format!(" ({} read as failed)", section.read_failed.join(", "))
    } else {
        String::new()
    };
    Some(format!(
        "{place}the summary counts {passed} passed and {failed} failed, the test lines {read_passed} passed and \
         {read_failed} failed{stray}"
    ))
}
