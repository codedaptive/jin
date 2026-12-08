use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{id_matches_text, seal_full_receipt, seal_receipt, DurationWord, Durations, FullReceipt, NotFinite, Number, Repeated, ReproducesPart};

fn number(name: &str, value: f64) -> Number {
    Number { name: name.into(), value, unit: "ms".into() }
}

fn full(numbers: Vec<Number>, repeats: Repeated, tolerance: f64) -> FullReceipt {
    FullReceipt {
        receipt: fixture_receipt(),
        numbers,
        reproduces: Some(ReproducesPart { repeats, tolerance, agreed: true }),
        replaces: vec![],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    }
}

#[test]
fn sealing_sets_the_id_over_the_added_parts() {
    let plain = FullReceipt {
        receipt: fixture_receipt(),
        numbers: vec![],
        reproduces: None,
        replaces: vec![],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    };
    let sealed = seal_full_receipt(plain.clone()).unwrap();
    assert_eq!(sealed, seal_receipt(fixture_receipt()), "no added parts");
    assert_eq!(sealed.receipt.id, FIXTURE_ID, "no added parts");
    let mut words = fixture_receipt();
    words.time.wall_seconds = 9.0;
    words.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    let full_sealed = seal_full_receipt(FullReceipt { receipt: words.clone(), ..plain.clone() }).unwrap();
    assert_eq!(full_sealed.text, seal_receipt(words).text, "duration words use the same id path");
    assert_eq!(full_sealed.receipt.time.wall_seconds, 0.0);
    assert!(id_matches_text(&serde_json::from_str(&full_sealed.text).unwrap()));
    let back: FullReceipt = serde_json::from_str(&full_sealed.text).unwrap();
    assert_eq!(back.receipt, full_sealed.receipt);

    let rows = [
        (
            "with numbers",
            FullReceipt { numbers: vec![number("latency", 12.5)], ..plain.clone() },
            "\n  \"numbers\": [\n    {\n      \"name\": \"latency\",\n",
        ),
        (
            "with replaces",
            FullReceipt { replaces: vec!["0123456789abcdef".into(), "fedcba9876543210".into()], ..plain.clone() },
            "\n  \"replaces\": [\n    \"0123456789abcdef\",\n    \"fedcba9876543210\"\n  ],\n",
        ),
        (
            "with settles",
            FullReceipt {
                replaces: vec!["0123456789abcdef".into(), "fedcba9876543210".into()],
                settles: vec!["0123456789abcdef".into()],
                ..plain.clone()
            },
            "\n  \"settles\": [\n    \"0123456789abcdef\"\n  ],\n",
        ),
        (
            "with skipped names",
            FullReceipt { skipped_tests: vec!["t::slow".into()], ..plain.clone() },
            "\n    \"skipped\": 2,\n    \"skipped_names\": [\n      \"t::slow\"\n    ]\n  },\n",
        ),
        (
            "not counted",
            FullReceipt { not_counted: true, ..plain },
            "\n    \"missing\": [\n      \"t::gone\"\n    ],\n    \"not_counted\": true\n  },\n  \"time\": {\n",
        ),
    ];
    for (case, full, part) in rows {
        let counted = !full.not_counted;
        let sealed = seal_full_receipt(full).unwrap();
        for count in ["\"passed\": ", "\"failed\": ", "\"skipped\": "] {
            assert_eq!(sealed.text.contains(count), counted, "{case}: {count}");
        }
        assert_ne!(sealed.receipt.id, FIXTURE_ID, "{case}");
        assert!(sealed.text.contains(part), "{case}: {}", sealed.text);
        assert!(sealed.text.contains(&format!("\n  \"id\": \"{}\",\n", sealed.receipt.id)), "{case}: {}", sealed.text);
        let back: FullReceipt = serde_json::from_str(&sealed.text).unwrap();
        assert_eq!(back.receipt, sealed.receipt, "{case}: the sealed receipt equals its read-back");
    }
}

#[test]
fn a_value_that_is_not_finite_is_refused_by_name() {
    let receipt = || Repeated::Receipt("0123456789abcdef".into());
    let rows = [
        ("NaN number", full(vec![number("ok", 1.0), number("latency", f64::NAN)], receipt(), 0.1), "latency"),
        ("infinite claim", full(vec![], Repeated::Claim(number("rss", f64::INFINITY)), 0.1), "rss"),
        ("NaN tolerance", full(vec![], receipt(), f64::NAN), "tolerance"),
        (
            "number before claim before tolerance",
            full(vec![number("first", f64::NEG_INFINITY)], Repeated::Claim(number("rss", f64::NAN)), f64::NAN),
            "first",
        ),
    ];
    for (case, full, name) in rows {
        assert_eq!(seal_full_receipt(full), Err(NotFinite { name: name.into() }), "{case}");
    }
}
