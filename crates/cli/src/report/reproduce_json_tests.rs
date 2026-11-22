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
        unkept: None,
    }
}

/// check_json of `report`'s check, written out by hand.
const CHECK: &str = "{\"id\":\"speed\",\"kind\":\"measure\",\"level\":null,\"verdict\":\"proven\",\"tests\":null,\
                     \"receipt\":\"1111222233334444\",\"receipt_file\":null,\"answered\":false,\"ran_seconds\":null,\
                     \"failures\":[],\"gone\":[],\"reason\":null,\"missing_tool\":null,\"changed\":[],\
                     \"receipt_verdict\":null,\"platform\":null,\"covers\":[],\"local\":false,\"age_seconds\":null,\
                     \"here\":false,\"signature\":null,\"disputed\":[],\"replaces\":[],\"numbers\":[]}";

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
    let unkept = ReproduceReport {
        unkept: Some("not this folder's code".to_string()),
        ..report(Repeated::Receipt("aaaabbbbccccdddd".to_string()))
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
                 \"first\":{{\"value\":3,\"unit\":\"\"}},\"second\":null}}],\"cannot\":null,\"unkept\":null,\"exit\":1,\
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
                 \"cannot\":\"no commit\",\"unkept\":null,\"exit\":5,\"next\":\"N\"}}\n"
            ),
        ),
        (
            "a receipt not kept, with why",
            unkept,
            1,
            format!(
                "{{\"verb\":\"reproduce\",\"check\":{CHECK},\"repeats\":{{\"receipt\":\"aaaabbbbccccdddd\"}},\
                 \"tolerance\":0.1,\"agreed\":false,\"past\":[],\"cannot\":null,\
                 \"unkept\":\"not this folder's code\",\"exit\":1,\"next\":\"N\"}}\n"
            ),
        ),
    ];
    for (name, r, code, want) in rows {
        assert_eq!(reproduce_json(&r, code, "N"), want, "row: {name}");
    }
}
