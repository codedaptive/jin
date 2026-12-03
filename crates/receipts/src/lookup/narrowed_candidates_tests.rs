use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::{seal_receipt_built, OutsideEntry, OutsideState, StoredReceipt, Verdict};

use super::{fixture_base, fixture_reach, fixture_receipt, fixture_stored, narrowed_candidates, Narrowing};

#[test]
fn narrowed_candidates_keeps_the_admitted_in_order() {
    let signed = |id: &str, platform: &str, started: u64, verdict, build: &str| {
        let mut stored = fixture_stored(id, platform, started, verdict);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let one = signed("a1", "linux-x86_64", 10, Verdict::Proven, "build-one");
    let two = signed("a2", "linux-x86_64", 10, Verdict::Proven, "build-two");
    let three = signed("a3", "linux-x86_64", 10, Verdict::Proven, "build-one");
    let unsigned = fixture_stored("a4", "linux-x86_64", 40, Verdict::Proven);
    let candidates = vec![one.clone(), two.clone(), unsigned, three.clone()];
    let build = Narrowing { build: Some("build-one".into()), ..Default::default() };
    let later_failure = signed("failure", "linux-x86_64", 20, Verdict::Failed, "build-two");
    let not_available = signed("unavailable", "linux-x86_64", 20, Verdict::NotAvailable, "build-two");
    let other_platform = signed("mac", "macos-arm64", 20, Verdict::Failed, "build-two");
    let base = fixture_base(fixture_receipt("base", "linux-x86_64", 1, Verdict::Proven));
    let mut reach = fixture_reach("reach", "linux-x86_64", 20, Verdict::Failed, base);
    reach.receipt = seal_receipt_built(reach.receipt, "build-two").receipt;
    // A later other-build `--only` receipt stored as `Whole`, as a hand-placed scope file would say.
    let mut only = signed("only", "linux-x86_64", 20, Verdict::Failed, "build-two");
    only.receipt.selection = "only".into();
    only.receipt.only = Some(vec!["t::a".into()]);
    let with_cargo = |id: &str, started: u64, verdict, build: &str, version: &str| {
        let mut stored = fixture_stored(id, "linux-x86_64", started, verdict);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let here_pass = with_cargo("h1", 10, Verdict::Proven, "build-one", "1.80");
    let here_failure = with_cargo("h3", 20, Verdict::Failed, "build-two", "1.80");
    let tool_differs = with_cargo("h4", 20, Verdict::Proven, "build-one", "1.79");
    let unreadable = with_cargo("h5", 20, Verdict::Proven, "build-one", "(unreadable)");
    let on_mac = |id: &str, started: u64, verdict, build: &str| {
        let mut stored = fixture_stored(id, "macos-arm64", started, verdict);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), "1.79".into())]);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let mac_failure = on_mac("m1", 30, Verdict::Failed, "build-two");
    let mac_pass = on_mac("m2", 30, Verdict::Proven, "build-one");
    let here_with = |cargo: &str| Narrowing {
        here: Some(Here { platform: "linux-x86_64".into(), tools: BTreeMap::from([("cargo".into(), cargo.into())]) }),
        build: Some("build-one".into()),
        ..Default::default()
    };
    let here_build = here_with("1.80");
    let anywhere = Narrowing { build: Some("build-one".into()), ..Default::default() };
    let lab = |digest: &str| {
        vec![OutsideEntry { entry: "../lab".into(), state: OutsideState::Folder { digest: digest.into() } }]
    };
    let under = |id: &str, started: u64, verdict, build: &str, digest: &str| {
        let mut stored = fixture_stored(id, "linux-x86_64", started, verdict);
        stored.receipt.code.outside = lab(digest);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let x_pass = under("x1", 10, Verdict::Proven, "build-one", "x");
    let y_pass = under("y1", 5, Verdict::Proven, "build-one", "y");
    let y_failure = under("y2", 20, Verdict::Failed, "build-two", "y");
    let y_newer = under("y3", 20, Verdict::Proven, "build-one", "y");
    let outside_x = Narrowing { build: Some("build-one".into()), outside: Some(lab("x")), ..Default::default() };
    let not_asked = Narrowing { build: Some("build-one".into()), ..Default::default() };
    // Each row: case, candidates, narrowing, candidates kept.
    let rows: Vec<(&str, Vec<StoredReceipt>, Narrowing, Vec<StoredReceipt>)> = vec![
        ("defaults keep every signed receipt, of any build", vec![one.clone(), two.clone(), three.clone()],
            Narrowing::default(), vec![one.clone(), two, three]),
        ("defaults: later unsigned shadows earlier signed receipts", candidates.clone(), Narrowing::default(), vec![]),
        ("later unsigned shadows earlier same-platform receipts", candidates, build.clone(), vec![]),
        ("other-build failure shadows admitted pass", vec![one.clone(), later_failure], build.clone(), vec![]),
        ("not available has no class", vec![one.clone(), not_available], build.clone(), vec![one.clone()]),
        ("another platform does not shadow", vec![one.clone(), other_platform], build.clone(), vec![one.clone()]),
        ("reach does not shadow whole", vec![one.clone(), reach], build.clone(), vec![one.clone()]),
        ("only does not shadow whole", vec![one.clone(), only], build, vec![one]),
        ("here: a newer build-refused receipt on this platform shadows", vec![here_pass.clone(), here_failure],
            here_build.clone(), vec![]),
        ("here: a newer receipt whose tool differs hides an older matching one",
            vec![here_pass.clone(), tool_differs], here_build.clone(), vec![]),
        ("here: a receipt recorded (unreadable) is refused", vec![unreadable], here_build.clone(), vec![]),
        ("here: unreadable now refuses a 1.80 receipt", vec![here_pass.clone()], here_with("(unreadable)"), vec![]),
        ("here: a newer receipt from another platform neither answers nor shadows",
            vec![here_pass.clone(), mac_failure, mac_pass.clone()], here_build, vec![here_pass]),
        ("here None: another platform with other tools is kept", vec![mac_pass.clone()], anywhere, vec![mac_pass]),
        ("outside: a newer receipt under another state hides the older matching one",
            vec![x_pass.clone(), y_newer], outside_x.clone(), vec![]),
        ("outside: the newer matching receipt is kept, the older under another state dropped",
            vec![x_pass.clone(), y_pass.clone()], outside_x.clone(), vec![x_pass.clone()]),
        ("outside: a lone candidate under another state is dropped", vec![y_pass.clone()], outside_x, vec![]),
        ("outside not asked: every state answers", vec![x_pass.clone(), y_pass.clone()], not_asked.clone(),
            vec![x_pass.clone(), y_pass]),
        ("outside not asked: the newer refused receipt shadows", vec![x_pass, y_failure], not_asked, vec![]),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, candidates, narrowing, kept)| {
        let got = narrowed_candidates(&candidates, &narrowing);
        (got != kept).then_some((case, got, kept))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
