use super::exited_times::exited_times;
use super::reader::Reader;
use crate::text::RunLog;
use crate::TestTime;

type Row<'a> = (&'a str, Reader, Option<Reader>, &'a str, Vec<TestTime>);

const CARGO_LOG: &str = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c4d)

running 1 test
test tests::a ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
";

#[test]
fn exited_times_reads_with_the_reader_or_the_counted_reader() {
    let cargo_times = vec![
        TestTime { name: "unittests src/lib.rs".to_string(), seconds: 0.42 },
        TestTime { name: "Doc-tests adder".to_string(), seconds: 0.03 },
    ];
    let rows: Vec<Row<'_>> = vec![
        ("a runner with no read_times", Reader::Pytest, None, CARGO_LOG, Vec::new()),
        ("a command check with no counted reader", Reader::Command, None, CARGO_LOG, Vec::new()),
        (
            "a command check whose counted runner has no read_times",
            Reader::Command,
            Some(Reader::Pytest),
            CARGO_LOG,
            Vec::new(),
        ),
        ("the cargo reader on a cargo log", Reader::Cargo, None, CARGO_LOG, cargo_times.clone()),
        ("a command check whose counted reader is cargo", Reader::Command, Some(Reader::Cargo), CARGO_LOG, cargo_times),
    ];
    for (case, reader, counted, text, expected) in rows {
        let log = RunLog::text(text);
        assert_eq!(exited_times(reader, counted, &log, None), expected, "{case}");
    }
}
