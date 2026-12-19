use std::collections::BTreeMap;

pub(crate) fn added(questions: &[(String, Vec<String>)], placed: &[(String, String)]) -> Vec<(String, Vec<String>)> {
    let mut covered = BTreeMap::new();
    let mut order = Vec::new();
    for (name, among) in questions {
        covered.entry(name).or_insert_with(|| {
            order.push(name);
            Vec::new()
        }).extend(among.iter());
    }
    let mut more = Vec::new();
    for name in order {
        let among = &covered[name];
        let paths: Vec<String> = placed.iter()
            .filter(|(zone, path)| zone != name && !among.iter().any(|p| cjin_cases::path_within(p, path)))
            .map(|(_, path)| path.clone()).collect();
        if !paths.is_empty() {
            more.push((name.clone(), paths));
        }
    }
    more
}
