use super::read_times::read_times;

const PYTEST: &str = include_str!("testdata/pytest-skips.xml");

const SUREFIRE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuite name="com.example.AppTest" time="1.204" tests="4" errors="0" skipped="0" failures="1">
  <properties><property name="java.version" value="21"/></properties>
  <testcase name="adds" classname="com.example.AppTest" time="0.012"/>
  <testcase name="fails" classname="com.example.AppTest" time="1.1">
    <failure message="expected: &lt;3&gt; but was: &lt;4&gt;" type="org.opentest4j.AssertionFailedError">trace</failure>
  </testcase>
  <testcase name="untimed" classname="com.example.AppTest"/>
  <testcase name="badly" classname="com.example.AppTest" time="1,5"/>
  <testcase name="backwards" classname="com.example.AppTest" time="-0.5"/>
  <testcase name="forever" classname="com.example.AppTest" time="inf"/>
  <testcase classname="com.example.AppTest" time="0.3"/>
  <testcase name="bare" time="2"/>
</testsuite>
"#;

type Row<'a> = (&'a str, &'a str, Vec<(&'a str, f64)>);

#[test]
fn read_times_gives_each_timed_testcase_in_document_order() {
    let rows: [Row; 4] = [
        (
            "pytest",
            PYTEST,
            vec![
                ("test_skips.test_pass", 0.0),
                ("test_skips.test_skip", 0.0),
                ("test_skips.test_xfail", 0.0),
                ("test_skips.test_xpass", 0.0),
            ],
        ),
        ("surefire", SUREFIRE, vec![("com.example.AppTest.adds", 0.012), ("com.example.AppTest.fails", 1.1), ("bare", 2.0)]),
        ("not xml", "<testsuite><testcase name=\"a\" time=\"1\"/>", vec![]),
        ("empty", "", vec![]),
    ];
    for (label, text, expected) in rows {
        let got: Vec<(String, f64)> =
            read_times(text.as_bytes()).into_iter().map(|time| (time.name, time.seconds)).collect();
        let expected: Vec<(String, f64)> = expected.into_iter().map(|(name, s)| (name.to_string(), s)).collect();
        assert_eq!(got, expected, "{label}");
    }
}
