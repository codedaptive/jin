// codechi:test zut
use crate::{settings_from_places, PlaceRead, SettingsFile};
use cjin_cases::listing_settings;

const SETTINGS: &str = "levels = [\"zut\", \"zit\"]\noutside = [\"vendor\"]\n";

fn read(code_chi: PlaceRead, legacy: PlaceRead) -> SettingsFile {
    settings_from_places(code_chi, legacy).unwrap().unwrap()
}

fn code_chi() -> SettingsFile {
    read(PlaceRead::Table(SETTINGS.parse().unwrap()), PlaceRead::Absent)
}

fn legacy() -> SettingsFile {
    read(PlaceRead::Absent, PlaceRead::Text(SETTINGS.into()))
}

#[test]
fn names_the_place_that_held_the_settings() {
    for (file, name) in [(code_chi(), ".code-chi/jin.toml"), (legacy(), "jin.toml")] {
        assert_eq!(file.name, name);
        assert_eq!(file.config.levels, ["zut", "zit"]);
        assert_eq!(file.config.outside, ["vendor"]);
    }
}

#[test]
fn equivalent_nonempty_settings_have_the_same_place_free_listing_input() {
    let chi = listing_settings(&code_chi().config);
    assert_eq!(chi, listing_settings(&legacy().config));
    assert!(chi.contains("vendor"));
    assert!(chi.contains("zut"));
}
