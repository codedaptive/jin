use crate::{CheckFile, CheckIndex, MeasureNumber};

fn generated_file(path: &str, prefix: &str, count: usize) -> CheckFile {
    let mut text = String::new();
    for i in 0..count {
        let run = if i % 10 == 0 { "bench.sh" } else { "cargo test" };
        text.push_str(&format!("[[check]]\nid = \"{prefix}{i}\"\nrun = \"{run}\"\n"));
        match i % 10 {
            1 => text.push_str(&format!("covers = [\n  \"src/a{i}\",\n  \"tests/b{i}\"]\n")),
            2 => text.push_str(&format!("covers = [\"dé{i}\", \"tests/b{i}\"]\n\n\n")),
            _ => text.push_str(&format!("covers = [\"src/a{i}\", \"tests/b{i}\"]\n\n\n")),
        }
        if i % 10 == 0 {
            text.push_str(&format!("kind = \"measure\"\nnumbers = {{ p50_ms = {{ max = {i} }} }}\n"));
        } else {
            text.push_str("\n\n");
        }
    }
    CheckFile { path: path.into(), text }
}

#[test]
fn check_index_reads_each_file_once_for_checks_positions_and_numbers() {
    let files = [generated_file("jin.toml", "r", 800), generated_file("x/jin.toml", "x", 5)];
    let parses = crate::read_counts::PARSES.with(|n| n.get());
    let indexes = crate::read_counts::LINE_INDEXES.with(|n| n.get());
    let index = CheckIndex::new(&files);
    assert_eq!(crate::read_counts::PARSES.with(|n| n.get()) - parses, 0);
    assert_eq!(crate::read_counts::LINE_INDEXES.with(|n| n.get()) - indexes, 0);

    let checked = index.checks(&|_| false);
    assert_eq!(checked.problems, Vec::new());
    assert_eq!(checked.checks.len(), 805);
    let answers: Vec<_> = checked.checks.iter().map(|check| {
        (index.cover_positions(check), index.measure_numbers(check))
    }).collect();

    // Each table occupies eight lines; covers start on line 8*i+4, with multiline items on the next two lines.
    // Columns count characters: the second quote after "dé2" is 18, not its byte column 19.
    for (at, positions) in [
        (0, vec![(4, 11), (4, 21)]),
        (1, vec![(13, 3), (14, 3)]),
        (2, vec![(20, 11), (20, 18)]),
        (800, vec![(4, 11), (4, 21)]),
    ] {
        assert_eq!(answers[at].0, positions, "{}", checked.checks[at].id);
    }
    assert_eq!(answers[0].1, vec![MeasureNumber { name: "p50_ms".into(), min: None, max: Some(0.0) }]);
    assert_eq!(answers[10].1, vec![MeasureNumber { name: "p50_ms".into(), min: None, max: Some(10.0) }]);
    assert_eq!(answers[1].1, Vec::new());
    assert_eq!(crate::read_counts::PARSES.with(|n| n.get()) - parses, 2);
    assert_eq!(crate::read_counts::LINE_INDEXES.with(|n| n.get()) - indexes, 2);
}
