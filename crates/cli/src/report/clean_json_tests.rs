use super::clean_json;

#[test]
fn wo_cli_77b_clean_json() {
    let rows: &[(&[&str], u64, &str)] = &[
        (
            &[".jin/logs/0123456789abcdef.log", ".jin/moved-results/1700000000000/results.xml"],
            2_592_000_000,
            "{\"verb\":\"clean\",\"older_than_ms\":2592000000,\"logs\":[\".jin/logs/0123456789abcdef.log\"],\
             \"moved_results\":[\".jin/moved-results/1700000000000/results.xml\"],\"exit\":0,\"next\":\"ccjin run\"}\n",
        ),
        (
            &[],
            45_000,
            "{\"verb\":\"clean\",\"older_than_ms\":45000,\"logs\":[],\"moved_results\":[],\"exit\":0,\
             \"next\":\"ccjin run\"}\n",
        ),
    ];
    for (removed, age, expected) in rows {
        let removed: Vec<String> = removed.iter().map(|p| (*p).to_owned()).collect();
        assert_eq!(clean_json(&removed, *age, 0, "ccjin run"), *expected, "{removed:?} {age}");
    }
}
