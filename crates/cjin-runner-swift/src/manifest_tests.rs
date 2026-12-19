// codechi:test zut
use super::manifest;

#[test]
fn a_target_depends_only_on_the_library_targets_it_names() {
    let dump = r#"{"targets":[
        {"name":"Core","type":"regular","path":"Sources/Core"},
        {"name":"Tool","type":"executable","path":"Sources/Tool"},
        {"name":"Macros","type":"macro","path":"Sources/Macros"},
        {"name":"CoreTests","type":"test","path":"Tests/CoreTests","dependencies":[
            {"byName":["Core",null]}, {"target":["Tool",null]}, {"byName":["Macros",null]}
        ]}
    ]}"#;
    let places = manifest(&std::env::temp_dir(), "", dump).unwrap().places;
    let tests = places.iter().find(|p| p.name == "CoreTests").unwrap();
    for (name, kept) in [("Tool", false), ("Macros", false), ("Core", true)] {
        assert_eq!(tests.deps.iter().any(|d| d == name), kept, "dependency {name}");
    }
    for (name, library) in [("Core", true), ("Tool", false), ("Macros", false), ("CoreTests", false)] {
        assert_eq!(places.iter().find(|p| p.name == name).map(|p| p.library), Some(library), "library {name}");
    }
    assert_eq!(tests.deps, vec!["Core"], "CoreTests dependencies");
    assert!(tests.products.is_empty(), "CoreTests products: {:?}", tests.products);
}
