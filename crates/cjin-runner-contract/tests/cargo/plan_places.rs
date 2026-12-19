// codechi:test zit
use super::review_k12::{isolated, write};
use super::*;
use cjin_ting::TingError;

#[test]
fn plan_places_uses_compiled_sources_kept_by_listing() {
    if !isolated("cargo::plan_places::plan_places_uses_compiled_sources_kept_by_listing") {
        return;
    }
    fixture("cargo", &["Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs", "crates/a/src/m.rs"], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
        write(top, "crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n");
        write(top, "crates/a/src/lib.rs", "mod m;\n");
        write(top, "crates/a/src/m.rs", "#[test] fn t() {}\n");
        let visible = ["Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs", "crates/a/src/m.rs"]
            .into_iter().map(str::to_owned).collect();
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let ting = ting_fake::Fake::default();
        let found = Cargo::new(ctx, &visible).with_build_reads(&store).with_ting(&ting)
            .list(config, "crates/a").unwrap();
        assert!(found.tests.iter().any(|id| id.ends_with("::m::t")), "{:?}", found.tests);
        write(Path::new(&std::env::var_os("CARGO_HOME").unwrap()), "config.toml", "this is not valid TOML = [");
        let error = TingError::Other("placement failed".into());
        let failing = crate::plan_places::Answer(Some(error.clone()));
        let runner = Cargo::new(ctx, &visible).with_build_reads(&store).with_ting(&failing);
        assert_eq!(runner.plan_places(config, "crates/a", &found.tests), Vec::<String>::new());
        assert_eq!(runner.ting_not_ready(), Some(error));
    });
}
