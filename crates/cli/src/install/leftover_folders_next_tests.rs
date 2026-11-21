use std::path::Path;

use super::leftover_folders_next::leftover_folders_next;

#[test]
fn each_folder_is_named_in_the_given_order() {
    let lead = "the record is removed; remove each of these folders by hand only if it is empty: ";
    assert_eq!(leftover_folders_next(&[Path::new("/h/.local")]), format!("{lead}/h/.local"));
    let three = [Path::new("/h/.local/state/tensile"), Path::new("/h/.local"), Path::new("/h/.local/state")];
    assert_eq!(leftover_folders_next(&three), format!("{lead}/h/.local/state/tensile, /h/.local, /h/.local/state"));
}
