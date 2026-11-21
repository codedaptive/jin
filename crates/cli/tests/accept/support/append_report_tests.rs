use std::fs;

use super::append_report::append_report_to;
use super::World;

#[test]
fn appends_each_line_making_the_folder() {
    let w = World::new();
    let path = w.root.join("deep/report.txt");
    append_report_to(&path, "item 01 PASS one");
    append_report_to(&path, "item 02 FAIL two");
    assert_eq!(fs::read_to_string(&path).unwrap(), "item 01 PASS one\nitem 02 FAIL two\n");
}
