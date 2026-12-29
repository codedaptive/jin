use super::{owner, Compilation, Process};

#[test]
fn owner_uses_dep_info_despite_unresolved_trace_paths() {
    let units = [Compilation {
        message: serde_json::json!({"target":{"kind":["bin"], "name":"tool"}, "profile":{"test":false}}),
        package: "tools".into(), image: "/work/target/tool".into(), hash: "built".into(), fresh: false,
    }];
    for (image, extra) in [("/blocked\0parent/rustc", "/work/other.d"), ("/bin/rustc", "/blocked\0parent/other.d")] {
        let process = Process {
            image: image.into(),
            paths: [("/work/target/tool.d".into(), cjin_rows::WT), (extra.into(), cjin_rows::STAT)].into(),
            ..Default::default()
        };
        assert_eq!(owner(&units, &process), Ok(Some(0)), "{image:?} {extra:?}");
    }
}
