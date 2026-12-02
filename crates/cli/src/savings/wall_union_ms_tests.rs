use super::wall_union_ms;

type Row<'a> = (&'a str, &'a [(u64, f64)], f64);

#[test]
fn wo_cli_67_wall_union_ms() {
    let rows: &[Row<'_>] = &[
        ("disjoint", &[(0, 1.0), (2000, 2.0)], 3000.0),
        ("overlapping", &[(0, 2.0), (1000, 2.0)], 3000.0),
        ("touching", &[(0, 1.0), (1000, 2.0)], 3000.0),
        ("nested", &[(0, 3.0), (1000, 1.0)], 3000.0),
        ("unsorted", &[(4000, 1.0), (0, 2.0), (1000, 2.0)], 4000.0),
        ("invalid", &[(0, f64::NAN), (0, -1.0), (1000, 1.0)], 1000.0),
        ("empty", &[], 0.0),
    ];
    for (name, spans, expected) in rows {
        assert_eq!(wall_union_ms(spans), *expected, "{name}");
    }
}
