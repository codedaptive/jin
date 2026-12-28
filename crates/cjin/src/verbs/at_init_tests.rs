// codechi:test zut
use super::at_init::at_init;
use cjin_cases::ToolFault;

#[test]
fn only_a_listing_incomplete_fault_takes_the_init_slower_path() {
    for (case, fault, expected) in [
        (
            "listing incomplete",
            ToolFault::listing_incomplete(),
            ToolFault::new("listing-incomplete", "The same command once the runner lists its tests whole, or the declarations written by hand"),
        ),
        (
            "tool missing",
            ToolFault::new("tool-missing", "python installed, then the same command"),
            ToolFault::new("tool-missing", "python installed, then the same command"),
        ),
    ] {
        assert_eq!(at_init(&fault), expected, "{case}");
    }
}
