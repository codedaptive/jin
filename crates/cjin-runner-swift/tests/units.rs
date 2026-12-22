// codechi:test zit
#![cfg(unix)]
//! `cjin init`'s build units of a Swift package (k11 review): a product of a local package named without its package
//! (`.byName`), and one named with a package whose identity is written in another case, both resolve to the local
//! package's targets.
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn local_products_by_name_and_by_identity_in_any_case_resolve_to_their_targets() {
    let made = std::env::temp_dir().join(format!("cjin-swift-units-{}", std::process::id()));
    let _ = fs::remove_dir_all(&made);
    fs::create_dir_all(&made).unwrap();
    let top = made.canonicalize().unwrap();
    for folder in ["Sources/App", "Sources/Tool", "Kit/Sources/KitCore"] {
        fs::create_dir_all(top.join(folder)).unwrap();
    }
    let kit = top.join("Kit");
    let app = format!(r#"{{"name": "Top", "products": [], "dependencies": [{{"fileSystem": [{{"identity": "kitpkg", "path": "{}"}}]}}],
        "targets": [
        {{"name": "App", "type": "regular", "dependencies": [{{"byName": ["Kit", null]}}]}},
        {{"name": "Tool", "type": "regular", "dependencies": [{{"product": ["Kit", "KitPkg", null, null]}}]}}
    ]}}"#, kit.display());
    let library = r#"{"name": "KitPkg", "products": [{"name": "Kit", "targets": ["KitCore", "KitTool", "KitMacros"]}], "dependencies": [],
        "targets": [{"name": "KitCore", "type": "regular", "dependencies": []},
        {"name": "KitTool", "type": "executable", "dependencies": []}, {"name": "KitMacros", "type": "macro", "dependencies": []}]}"#;
    fs::write(top.join("top.json"), app).unwrap();
    fs::write(top.join("kit.json"), library).unwrap();
    let swift = top.join("swift");
    fs::write(&swift, format!("#!/bin/sh\ncase \"$PWD\" in\n  */Kit) cat '{}' ;;\n  *) cat '{}' ;;\nesac\n",
        top.join("kit.json").display(), top.join("top.json").display())).unwrap();
    fs::set_permissions(&swift, fs::Permissions::from_mode(0o755)).unwrap();
    let scratch = top.join("scratch");
    let units = cjin_runner_swift::units(&top, &[String::new()], Some(swift.to_str().unwrap()), &scratch).unwrap();
    for name in ["App", "Tool"] {
        let (_, _, deps, _) = units.iter().find(|(n, ..)| n == name).unwrap_or_else(|| panic!("{units:?}"));
        assert_eq!(deps, &vec!["Kit/Sources/KitCore".to_string()], "{name}: {units:?}");
    }
    let _ = fs::remove_dir_all(&made);
}

/// k12 review, list two: a product named under the alias its package is given (`.package(name: "Fancy", path:)`, so
/// the manifest names package `Fancy`, whose identity is `kitdir`), with a module alias, and whose name is not its
/// target's, resolves to the target the package exports it from.
#[test]
fn a_product_named_under_its_packages_alias_resolves_to_the_target_it_exports() {
    let made = std::env::temp_dir().join(format!("cjin-swift-alias-{}", std::process::id()));
    let _ = fs::remove_dir_all(&made);
    fs::create_dir_all(&made).unwrap();
    let top = made.canonicalize().unwrap();
    for folder in ["Sources/App", "kitdir/Sources/KitCore"] {
        fs::create_dir_all(top.join(folder)).unwrap();
    }
    let kit = top.join("kitdir");
    let app = format!(r#"{{"name": "Top", "products": [], "dependencies": [{{"fileSystem": [{{"identity": "kitdir",
        "nameForTargetDependencyResolutionOnly": "Fancy", "path": "{}"}}]}}],
        "targets": [{{"name": "App", "type": "regular", "dependencies": [{{"product": ["KitProduct", "Fancy", {{"KitCore": "AliasCore"}}, null]}}]}}]}}"#,
        kit.display());
    let library = r#"{"name": "KitPkg", "products": [{"name": "KitProduct", "targets": ["KitCore"]}], "dependencies": [],
        "targets": [{"name": "KitCore", "type": "regular", "dependencies": []}]}"#;
    fs::write(top.join("top.json"), app).unwrap();
    fs::write(top.join("kit.json"), library).unwrap();
    let swift = top.join("swift");
    fs::write(&swift, format!("#!/bin/sh\ncase \"$PWD\" in\n  */kitdir) cat '{}' ;;\n  *) cat '{}' ;;\nesac\n",
        top.join("kit.json").display(), top.join("top.json").display())).unwrap();
    fs::set_permissions(&swift, fs::Permissions::from_mode(0o755)).unwrap();
    let units = cjin_runner_swift::units(&top, &[String::new()], Some(swift.to_str().unwrap()), &top.join("scratch")).unwrap();
    let (_, _, deps, _) = units.iter().find(|(n, ..)| n == "App").unwrap_or_else(|| panic!("{units:?}"));
    assert_eq!(deps, &vec!["kitdir/Sources/KitCore".to_string()], "{units:?}");
    let _ = fs::remove_dir_all(&made);
}
