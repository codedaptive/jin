use super::filter_name::filter_name;

#[test]
fn filter_name_is_the_form_swift_test_filter_takes() {
    let rows = [
        ("-[ArithTests.XCArithTests testAddFails]", "ArithTests.XCArithTests/testAddFails"),
        ("XCLib.testTwice", "XCLib/testTwice"),
        ("plain", "plain"),
    ];
    for (test, expected) in rows {
        assert_eq!(filter_name(test), expected, "{test}");
    }
}
