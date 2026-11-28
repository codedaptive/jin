use super::read_junit::read_junit;
use crate::{TestEntry, TestOutcome};

fn failed(name: &str, place: Option<&str>, message: Option<&str>) -> TestEntry {
    TestEntry {
        name: name.to_string(),
        outcome: TestOutcome::Failed,
        place: place.map(str::to_string),
        message: message.map(str::to_string),
        flaky: false,
    }
}

const MAVEN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuite name="com.example.CalcTest" tests="3" failures="1" errors="0" skipped="1" time="0.05">
  <properties>
    <property name="java.version" value="21"/>
  </properties>
  <testcase name="adds" classname="com.example.CalcTest" time="0.01"/>
  <testcase name="divides" classname="com.example.CalcTest" time="0.02">
    <failure message="expected: &lt;2&gt; but was: &lt;3&gt;" type="org.opentest4j.AssertionFailedError">org.opentest4j.AssertionFailedError: expected: &lt;2&gt; but was: &lt;3&gt;
	at com.example.CalcTest.divides(CalcTest.java:20)</failure>
  </testcase>
  <testcase name="later" classname="com.example.CalcTest">
    <skipped/>
  </testcase>
  <system-out><![CDATA[log line]]></system-out>
</testsuite>
"#;

#[test]
fn reads_a_maven_style_file() {
    assert_eq!(
        read_junit(MAVEN),
        Ok(vec![
            TestEntry::new("com.example.CalcTest.adds", TestOutcome::Passed),
            failed("com.example.CalcTest.divides", None, Some("expected: <2> but was: <3>")),
            TestEntry::new("com.example.CalcTest.later", TestOutcome::Skipped),
        ])
    );
}

const PYTEST: &str = r#"<?xml version="1.0" encoding="utf-8"?><testsuites><testsuite name="pytest" errors="1" failures="0" skipped="0" tests="2" time="0.1"><testcase classname="tests.test_a" name="test_ok" file="tests/test_a.py" line="3" time="0.001" /><testcase classname="tests.test_a" name="test_setup" file="tests/test_a.py" line="7" time="0.002"><error message="failed on setup with &quot;FileNotFoundError&quot;">trace</error></testcase></testsuite></testsuites>"#;

#[test]
fn reads_a_pytest_style_file() {
    assert_eq!(
        read_junit(PYTEST),
        Ok(vec![
            TestEntry::new("tests.test_a.test_ok", TestOutcome::Passed),
            failed(
                "tests.test_a.test_setup",
                Some("tests/test_a.py:7"),
                Some("failed on setup with \"FileNotFoundError\"")
            ),
        ])
    );
}

#[test]
fn reads_pytest_skip_xfail_and_xpass_as_recorded() {
    // Recorded from pytest 9.1.1 --junitxml; the path, hostname and timestamp are replaced with fixed text.
    assert_eq!(
        read_junit(include_str!("testdata/pytest-skips.xml")),
        Ok(vec![
            TestEntry::new("test_skips.test_pass", TestOutcome::Passed),
            TestEntry::new("test_skips.test_skip", TestOutcome::Skipped),
            TestEntry::new("test_skips.test_xfail", TestOutcome::Skipped),
            TestEntry::new("test_skips.test_xpass", TestOutcome::Passed),
        ])
    );
}

#[test]
fn reads_testcases_in_nested_suites_in_document_order() {
    let xml = r#"<testsuites><testsuite name="outer"><testcase name="one"/><testsuite name="inner"><testcase name="two"/></testsuite><testcase name="three"/></testsuite></testsuites>"#;
    let names: Vec<String> = read_junit(xml).unwrap().into_iter().map(|entry| entry.name).collect();
    assert_eq!(names, vec!["one", "two", "three"]);
}

#[test]
fn the_failure_text_in_cdata_gives_the_message() {
    let xml = "<testsuite><testcase name=\"t\"><failure><![CDATA[\n  assert 1 < 2 && x\n  more]]></failure></testcase></testsuite>";
    assert_eq!(read_junit(xml), Ok(vec![failed("t", None, Some("assert 1 < 2 && x"))]));
}

#[test]
fn empty_text_is_the_empty_file_error() {
    assert_eq!(read_junit(""), Err("the results file is empty".to_string()));
    assert_eq!(read_junit("  \n\t\n"), Err("the results file is empty".to_string()));
}

#[test]
fn an_empty_testsuites_is_read_with_no_entries() {
    assert_eq!(read_junit("<testsuites/>"), Ok(vec![]));
    assert_eq!(read_junit("<?xml version=\"1.0\"?>\n<testsuites></testsuites>\n"), Ok(vec![]));
}

#[test]
fn a_truncated_file_is_an_error() {
    let truncated = &MAVEN[..MAVEN.find("<testcase name=\"later\"").unwrap()];
    let expected = format!("unclosed tag <testsuite> at the end of the file (byte {})", truncated.len());
    assert_eq!(read_junit(truncated), Err(expected));
    assert!(read_junit(r#"<testsuite><testcase name="a"#).is_err());
}

#[test]
fn a_mismatched_tag_is_an_error() {
    let xml = "<testsuite><testcase name=\"a\"></testsuite></testcase>";
    assert_eq!(read_junit(xml), Err("mismatched close </testsuite> for <testcase> at byte 30".to_string()));
}

#[test]
fn junk_after_the_root_is_an_error() {
    assert_eq!(
        read_junit("<testsuites/>\nexit status 1\n"),
        Err("text outside the root element at byte 13".to_string())
    );
}

#[test]
fn another_root_is_an_error_naming_it() {
    assert_eq!(
        read_junit("<html><body>502 Bad Gateway</body></html>"),
        Err("the results file's root element is <html>, not <testsuites> or <testsuite>".to_string())
    );
}

#[test]
fn a_testcase_with_no_name_is_an_error() {
    assert_eq!(
        read_junit(r#"<testsuite><testcase classname="C"/></testsuite>"#),
        Err("a <testcase> has no name attribute".to_string())
    );
}
