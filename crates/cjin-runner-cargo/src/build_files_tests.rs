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
        assert_eq!(files.classify(1, &units[1], &mut kinds, &mut edges, &|_| false, &|_| false), Ok(()), "{kind}");
        assert!(kinds.is_empty(), "{kind}");
        assert_eq!(edges, expected, "{kind}");
    }
}

#[test]
fn classify_cross_package_build_outputs() {
    let build = Path::new("/nonexistent-req173/target/debug/build");
    let meta = json!({"target_directory": "/nonexistent-req173/target", "packages": [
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
    assert_eq!(ambiguous.classify(1, &units[1], &mut reads, &mut edges[1], &|_| false, &|_| false), Ok(()));
    assert_eq!(edges[1], BTreeSet::from([0, 2]));
    let rows = [vec![Row::new(WT, "a-h-input", "h")], vec![], vec![Row::new(WT, "a-j-input", "j")]];
    let inputs = combined(1, &edges, &rows);
    assert!(inputs.contains(&rows[0][0]));
    assert!(inputs.contains(&rows[2][0]));

    let files = BuildFiles::new(&meta, &output, &units[..2]).unwrap();
    let git = Path::new("/nonexistent-req173/target/debug/git");
    for (label, kind, path, absent, expected) in [
        ("local read", WT, build.join("a-x/out/f"), false, Some(BTreeSet::from([0]))),
        ("registry read", WT, build.join("reg-x/out/f"), false, Some(BTreeSet::new())),
        ("git read", WT, build.join("gitp-x/out/f"), false, Some(BTreeSet::new())),
        ("local stat", STAT, build.join("a-x/out/f"), false, Some(BTreeSet::new())),
        ("unproduced", WT, build.join("zzz/out/f"), false, None),
        ("missing stat", STAT, git.into(), true, Some(BTreeSet::new())),
        ("missing read", WT, git.into(), true, Some(BTreeSet::new())),
        ("tracked or present stat", STAT, git.into(), false, None),
        ("tracked or present read", WT, git.into(), false, None),
        ("missing list", cjin_rows::LIST, git.into(), true, Some(BTreeSet::new())),
        ("missing read under a produced out", WT, build.join("a-x/out/f"), true, Some(BTreeSet::new())),
    ] {
        let mut kinds = BTreeMap::from([(path.clone(), kind)]);
        let mut edges = [BTreeSet::new(), BTreeSet::new()];
        let result = files.classify(1, &units[1], &mut kinds, &mut edges[1], &|_| false, &|p| absent && p == path);
        assert!(kinds.is_empty(), "{label}");
        let Some(expected) = expected else {
            assert!(result.is_err_and(|e| e.contains("did not attribute")), "{label}");
            continue;
        };
        assert_eq!(result, Ok(()), "{label}");
        assert_eq!(edges[1], expected, "{label}");
        if expected.contains(&0) {
            let rows = [vec![Row::new(WT, "a-input", "h")], vec![]];
            assert!(combined(1, &edges, &rows).contains(&rows[0][0]), "{label}");
        }
    }
}
