// codechi:test zut
use super::*;
use crate::combined::combined;
use cjin_rows::{Row, STAT, WT};
use serde_json::json;

#[test]
fn classify_own_package_build_outputs() {
    let target = Path::new("/nonexistent-req173/target");
    let build = target.join("debug/build");
    let meta = json!({"target_directory":target, "packages":[{"id":"a", "source":null}]});
    let output = json!({"reason":"build-script-executed", "package_id":"a", "out_dir":build.join("a-x/out")});
    let units = [
        ("custom-build", build.join("a-h/build_script_build")),
        ("lib", target.join("debug/deps/liba-h.rlib")),
    ].map(|(kind, image)| Compilation {
        message: json!({"package_id":"a", "target":{"kind":[kind]}}),
        image, package: "a".into(), hash: String::new(), fresh: false,
    });
    let files = BuildFiles::new(&meta, &output.to_string(), &units).unwrap();
    for (kind, expected) in [(WT, BTreeSet::from([0])), (STAT, BTreeSet::new())] {
        let mut kinds = BTreeMap::from([(build.join("a-x/out/f"), kind)]);
        let mut edges = BTreeSet::new();
        assert_eq!(files.classify(1, &units[1], &mut kinds, &mut edges, ReadChecks { declared: &|_| false, absent: &|_| false, unreadable: &mut |_, _| false }), BTreeSet::new(), "{kind}");
        assert!(kinds.is_empty(), "{kind}");
        assert_eq!(edges, expected, "{kind}");
    }
}

#[test]
fn classify_cross_package_build_outputs() {
    let root = tempfile::tempdir().unwrap();
    let target = crate::cargo_path(root.path(), plain_path::canonical).unwrap().join("target");
    let build = target.join("debug/build");
    let meta = json!({"target_directory": target, "packages": [
        {"id":"a", "source":null}, {"id":"b", "source":null},
        {"id":"reg", "source":"registry+https://github.com/rust-lang/crates.io-index"},
        {"id":"gitp", "source":"git+https://example.invalid/gitp#0123abcd"}
    ]});
    let output = ["a", "reg", "gitp"].map(|id| json!({
        "reason":"build-script-executed", "package_id":id, "out_dir":build.join(format!("{id}-x/out"))
    }).to_string()).join("\n");
    let units = [("a", "a-h"), ("b", "b-h"), ("a", "a-j")].map(|(id, dir)| Compilation {
        message: json!({"package_id":id, "target":{"kind":["custom-build"]}}),
        image: build.join(dir).join("build_script_build"),
        package: id.into(), hash: String::new(), fresh: false,
    });
    let ambiguous = BuildFiles::new(&meta, &output, &units).unwrap();
    let mut reads = BTreeMap::from([(build.join("a-x/out/f"), WT)]);
    let mut edges = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    assert_eq!(ambiguous.classify(1, &units[1], &mut reads, &mut edges[1], ReadChecks { declared: &|_| false, absent: &|_| false, unreadable: &mut |_, _| false }), BTreeSet::new());
    assert_eq!(edges[1], BTreeSet::from([0, 2]));
    let rows = [vec![Row::new(WT, "a-h-input", "h")], vec![], vec![Row::new(WT, "a-j-input", "j")]];
    let inputs = combined(1, &edges, &rows);
    assert!(inputs.contains(&rows[0][0]));
    assert!(inputs.contains(&rows[2][0]));

    let files = BuildFiles::new(&meta, &output, &units[..2]).unwrap();
    let debug = build.parent().unwrap();
    let unexplained = |kind: &str, name: &str| Some(format!("{kind} {}", debug.join(name).display()));
    for (label, kind, name, absent, edge, gap, denied) in [
        ("local read", WT, "build/a-x/out/f", false, Some(0), None, false),
        ("registry read", WT, "build/reg-x/out/f", false, None, None, false),
        ("git read", WT, "build/gitp-x/out/f", false, None, None, false),
        ("local stat", STAT, "build/a-x/out/f", false, None, None, false),
        ("unproduced", WT, "build/zzz/out/f", false, None, unexplained("wt", "build/zzz/out/f"), false),
        ("missing stat", STAT, "git", true, None, None, false),
        ("missing read", WT, "git", true, None, None, false),
        ("tracked or present stat", STAT, "git", false, None, unexplained("stat", "git"), false),
        ("tracked or present read", WT, "git", false, None, unexplained("wt", "git"), false),
        ("denied read", WT, "git", false, None, None, true),
        ("missing list", cjin_rows::LIST, "git", true, None, None, false),
        ("missing read under a produced out", WT, "build/a-x/out/f", true, None, None, false),
    ] {
        let path = debug.join(name);
        let mut kinds = BTreeMap::from([(path.clone(), kind)]);
        let mut edges = [BTreeSet::new(), BTreeSet::new()];
        let mut asked = Vec::new();
        let result = files.classify(1, &units[1], &mut kinds, &mut edges[1], ReadChecks {
            declared: &|_| false,
            absent: &|p| absent && p == path,
            unreadable: &mut |p, k| { asked.push((p.to_owned(), k.to_owned())); denied && p == path },
        });
        assert!(!denied || asked.contains(&(path.clone(), "wt".to_owned())), "{label}");
        assert!(kinds.is_empty(), "{label}");
        assert_eq!(result, gap.into_iter().collect(), "{label}");
        assert_eq!(edges[1], edge.into_iter().collect(), "{label}");
        if edge.is_some() {
            let rows = [vec![Row::new(WT, "a-input", "h")], vec![]];
            assert!(combined(1, &edges, &rows).contains(&rows[0][0]), "{label}");
        }
    }
    let bin = "deps/a-0123456789abcdef.d";
    for (kind, name, info, read, gap) in [
        ("bin", "a", bin, "deps/a-0123456789abcdef", None),
        ("bin", "a", bin, "deps/a-fedcba9876543210",
            unexplained("wt", "deps/a-fedcba9876543210")),
        ("example", "demo", "examples/demo-0123456789abcdef.d", "examples/demo-0123456789abcdef", None),
        ("bin", "a", bin, "deps/libserde_derive-0123456789abcdef.dylib",
            unexplained("wt", "deps/libserde_derive-0123456789abcdef.dylib")),
        ("bin", "a", bin, "deps/other-0123456789abcdef",
            unexplained("wt", "deps/other-0123456789abcdef")),
    ] {
        let unit = Compilation {
            message: json!({"profile":{"test":false},"target":{"kind":[kind],"name":name}}),
            image: debug.join(name), package: "a".into(), hash: String::new(), fresh: false,
        };
        let mut kinds = BTreeMap::from([(debug.join(info), WT), (debug.join(read), WT)]);
        let mut edges = BTreeSet::new();
        let result = files.classify(0, &unit, &mut kinds, &mut edges, ReadChecks { declared: &|_| false, absent: &|_| false, unreadable: &mut |_, _| false });
        assert_eq!(result, gap.into_iter().collect(), "{read}");
        assert!(edges.is_empty() && kinds.is_empty(), "{read}");
    }
}
