use super::{reproduce_json, CheckReport, PastNumber, ReproduceReport, Verdict};
use receipts::{Number, Repeated, Verdict as R};

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.to_string(), value, unit: unit.to_string() }
}

fn report(repeats: Repeated) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport {
            id: "speed".to_string(),
            kind: "measure".to_string(),
            verdict: Verdict::Receipt(R::Proven),
            receipt: Some("1111222233334444".to_string()),
            ..CheckReport::default()
        },
        repeats,
        tolerance: 0.1,
        agreed: false,
        past: Vec::new(),
        cannot: None,
        first_verdict: None,
    }
}

/// check_json of `report`'s check, written out by hand.
const CHECK: &str = "{\"id\":\"speed\",\"kind\":\"measure\",\"level\":null,\"verdict\":\"proven\",\"tests\":null,\
                     \"receipt\":\"1111222233334444\",\"receipt_file\":null,\"moved_results\":null,\"answered\":false,\"ran_seconds\":null,\
                     \"ran_duration\":null,\"failures\":[],\"flaky\":[],\"gone\":[],\"reason\":null,\"missing_tool\":null,\"changed\":[],\
                     \"receipt_verdict\":null,\"platform\":null,\"covers\":[],\"local\":false,\
                     \"in_store_only\":false,\"age_seconds\":null,\"here\":false,\"disputed\":[],\
                     \"owed\":[],\"others\":[],\"replaces\":[],\"settles\":[],\"numbers\":[],\"notes\":[],\"caller_env\":[]}";

#[test]
fn reproduce_json_writes_one_object_with_its_members_in_order() {
    let receipt = ReproduceReport {
        past: vec![
            PastNumber { first: number("speed", 100.0, "ops"), second: Some(number("speed", 50.5, "ops")) },
            PastNumber { first: number("count", 3.0, ""), second: None },
        ],
        ..report(Repeated::Receipt("aaaabbbbccccdddd".to_string()))
    };
    let claim = ReproduceReport {
        tolerance: 0.6,
        agreed: true,
        cannot: Some("no commit".to_string()),
        ..report(Repeated::Claim(number("speed", 100.0, "ops")))
    };
    let rows = [
        (
            "a receipt with numbers past the tolerance",
            receipt,
            1,
            format!(
                "{{\"verb\":\"reproduce\",\"check\":{CHECK},\"repeats\":{{\"receipt\":\"aaaabbbbccccdddd\"}},\
                 \"tolerance\":0.1,\"agreed\":false,\"past\":[{{\"name\":\"speed\",\"first\":{{\"value\":100,\
                 \"unit\":\"ops\"}},\"second\":{{\"value\":50.5,\"unit\":\"ops\"}}}},{{\"name\":\"count\",\
                 \"first\":{{\"value\":3,\"unit\":\"\"}},\"second\":null}}],\"cannot\":null,\"exit\":1,\
                 \"next\":\"N\"}}\n"
            ),
        ),
        (
            "a claim, with a reason it cannot",
            claim,
            5,
            format!(
                "{{\"verb\":\"reproduce\",\"check\":{CHECK},\"repeats\":{{\"claim\":{{\"name\":\"speed\",\
                 \"value\":100,\"unit\":\"ops\"}}}},\"tolerance\":0.6,\"agreed\":true,\"past\":[],\
                 \"cannot\":\"no commit\",\"exit\":5,\"next\":\"N\"}}\n"
            ),
        ),
    ];
    for (name, r, code, want) in rows {
        assert_eq!(reproduce_json(&r, code, "N"), want, "row: {name}");
    }
}
