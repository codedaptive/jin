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
    let parses = crate::parses::PARSES.with(|n| n.get());
    let indexes = crate::line_indexes::LINE_INDEXES.with(|n| n.get());
    let index = CheckIndex::new(&files);
    assert_eq!(crate::parses::PARSES.with(|n| n.get()) - parses, 0);
    assert_eq!(crate::line_indexes::LINE_INDEXES.with(|n| n.get()) - indexes, 0);

    let checked = index.checks(&|_| false);
    assert_eq!(checked.problems, Vec::new());
    assert_eq!(checked.checks.len(), 805);
    let answers: Vec<_> = checked.checks.iter().map(|check| {
        (index.cover_positions(check), index.measure_numbers(check))
    }).collect();

    for (k, (check, (positions, measures))) in checked.checks.iter().zip(&answers).enumerate() {
        let (prefix, i) = if k < 800 { ("r", k) } else { ("x", k - 800) };
        assert_eq!(check.id, format!("{prefix}{i}"), "check {k}");
        let (want_positions, want_measures) = expected(i);
        assert_eq!(*positions, want_positions, "{}", check.id);
        assert_eq!(*measures, want_measures, "{}", check.id);
    }
    assert_eq!(crate::parses::PARSES.with(|n| n.get()) - parses, 2);
    assert_eq!(crate::line_indexes::LINE_INDEXES.with(|n| n.get()) - indexes, 2);
}

// Each table occupies eight lines; covers start on line 8*i+4;
// where i % 10 is 1, the two items sit on the next two lines at column 3.
// Columns count characters: the second quote after "dé2" is 18, not its byte column 19.
fn expected(i: usize) -> (Vec<(usize, usize)>, Vec<MeasureNumber>) {
    let line = 8 * i + 4;
    let digits = i.to_string().len();
    let positions = match i % 10 {
        1 => vec![(line + 1, 3), (line + 2, 3)],
        2 => vec![(line, 11), (line, 17 + digits)],
        _ => vec![(line, 11), (line, 20 + digits)],
    };
    let measures = match i % 10 {
        0 => vec![MeasureNumber { name: "p50_ms".into(), min: None, max: Some(i as f64) }],
        _ => Vec::new(),
    };
    (positions, measures)
}
