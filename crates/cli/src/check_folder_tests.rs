//! check_folder against the folder names receipts gives (validation/tensile/<check folder>).
use crate::check_folder;

#[test]
fn check_folder_cases() {
    let cases = [
        ("unit", "validation/tensile/unit"),
        ("Unit", "validation/tensile/unit-4e545960f1bffc13"),
    ];
    for (id, want) in cases {
        assert_eq!(check_folder(id), want, "check id {id:?}");
    }
}
