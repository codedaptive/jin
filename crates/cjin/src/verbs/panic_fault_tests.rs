// codechi:test zut
use std::any::Any;

#[test]
fn panic_fault() {
    let cases: [(&str, Box<dyn Any + Send>, &str); 3] = [
        (
            "static str",
            Box::new("boom"),
            "4:boom\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
        (
            "String",
            Box::new(String::from("lost")),
            "4:lost\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
        (
            "non-string",
            Box::new(42i32),
            "4:a panic with no message\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
    ];
    for (label, payload, expected) in cases {
        assert_eq!(crate::verbs::panic_fault::panic_fault(&*payload), expected, "{label}");
    }
}
