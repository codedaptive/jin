// codechi:test zut
use super::check_runners;
use cjin_cases::{JinConfig, RunnerConfig};

#[test]
fn check_runners_reads_every_character_and_every_earlier_runner() {
    let rows: [(&[&str], Option<&str>); 4] = [
        (&["rs", "rs2", "Rs"], None),
        (&["rs", "py\tx"], Some("\"py\\tx\"")),
        (&["rs", "py:"], Some("\"py:\"")),
        (&["rs", "py", "rs"], Some("\"rs\"")),
    ];
    for (names, refused) in rows {
        let runners = names
            .iter()
            .map(|name| RunnerConfig { name: name.to_string(), kind: "cargo".into(), roots: Vec::new(), program: None })
            .collect();
        let result = check_runners(&JinConfig { runners, ..JinConfig::default() });
        match refused {
            Some(name) => assert!(result.as_ref().is_err_and(|e| e.contains(name)), "{names:?}: {result:?}"),
            None => assert_eq!(result, Ok(()), "{names:?}"),
        }
    }
}
