// codechi:test zut
use cjin_cases::listing_settings;
use cjin_config::{settings_from_named, PlaceRead};

const BASE: &str = "levels=['zut','zit']
outside=['vendor']
caller_env=['FEATURE']
tools=['rustc']
[[runner]]
name='rs'
kind='cargo'
roots=['crates','extra']
[[runner]]
name='py'
kind='pytest'
roots=['tests']
program='python3'
[[zone]]
name='core'
paths=['crates','tests']
[feedback]
per_case=['tests/a.py']
recommendations=true
[limits]
test='1m'
[platforms]
linux=['os']
";

macro_rules! listing_settings_rows {
    ($( $test:ident: $from:literal => $to:literal, $same:literal );+ $(;)?) => {
        $(
            #[test]
            fn $test() {
                let base = settings_from_named(PlaceRead::Text(BASE.into()), "jin.toml".as_ref()).unwrap();
                let variant = BASE.replacen($from, $to, 1);
                assert_ne!(BASE, variant);
                let changed = settings_from_named(PlaceRead::Text(variant), "jin.toml".as_ref()).unwrap();
                assert_eq!(listing_settings(&base) == listing_settings(&changed), $same);
            }
        )+
    };
}

listing_settings_rows! {
    ignores_comments: "levels=" => "# configuration\nlevels=", true;
    ignores_formatting: "name='rs'\nkind='cargo'\nroots=['crates','extra']" =>
        "kind = 'cargo'\nname = 'rs'\nroots = [\n 'crates',\n 'extra',\n]", true;
    ignores_limits: "test='1m'" => "test='2m'", true;
    ignores_recommendations: "recommendations=true" => "recommendations=false", true;
    ignores_program: "program='python3'" => "program='python'", true;
    ignores_runner_name: "name='rs'" => "name='rust'", true;
    ignores_tools: "tools=['rustc']" => "tools=['python']", true;
    ignores_platforms: "linux=['os']" => "linux=['arch']", true;
    includes_roots: "roots=['tests']" => "roots=['other']", false;
    includes_root_order: "roots=['crates','extra']" => "roots=['extra','crates']", false;
    includes_kind: "kind='cargo'" => "kind='swift'", false;
    includes_levels: "'zut','zit'" => "'zut','rit'", false;
    includes_zone_name: "name='core'" => "name='app'", false;
    includes_zone_paths: "paths=['crates','tests']" => "paths=['crates']", false;
    includes_outside: "outside=['vendor']" => "outside=['third']", false;
    includes_caller_env: "caller_env=['FEATURE']" => "caller_env=['MODE']", false;
    includes_per_case: "per_case=['tests/a.py']" => "per_case=['tests/b.py']", false;
}
