// codechi:test zut
use crate::{
    table_watch_mode::TableWatchMode, watch_override::WatchOverride, watch_scope::WatchScope,
    ResolvedWatch, WatchCall, WatchConfig, WatchMode, WatchTable,
};

const PROVE: WatchConfig = WatchConfig::Table(WatchTable {
    mode: TableWatchMode::Files,
    scope: WatchScope::Prove,
    settle_ms: 42,
    prove: WatchOverride { mode: None, settle_ms: None },
});
const ALL: WatchConfig = WatchConfig::Table(WatchTable {
    mode: TableWatchMode::Files,
    scope: WatchScope::All,
    settle_ms: 42,
    prove: WatchOverride { mode: None, settle_ms: None },
});
const OVERLAY: WatchConfig = WatchConfig::Table(WatchTable {
    mode: TableWatchMode::Files,
    scope: WatchScope::All,
    settle_ms: 42,
    prove: WatchOverride { mode: Some(TableWatchMode::Directories), settle_ms: Some(19) },
});
const OVERLAY_OFF: WatchConfig = WatchConfig::Table(WatchTable {
    mode: TableWatchMode::Files,
    scope: WatchScope::All,
    settle_ms: 42,
    prove: WatchOverride { mode: Some(TableWatchMode::Off), settle_ms: Some(19) },
});
const TABLE_OFF: WatchConfig = WatchConfig::Table(WatchTable {
    mode: TableWatchMode::Off,
    scope: WatchScope::All,
    settle_ms: 500,
    prove: WatchOverride { mode: None, settle_ms: None },
});

macro_rules! resolve_rows {
    ($( $name:ident: $config:expr, $call:ident => $mode:ident, $ms:literal; )+) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(
                    $config.resolve(WatchCall::$call),
                    ResolvedWatch { mode: WatchMode::$mode, settle_ms: $ms },
                );
            }
        )+
    };
}

resolve_rows! {
    prove_scope_prove: PROVE, Prove => Files, 42;
    prove_scope_run: PROVE, Run => Off, 0;
    prove_scope_no_run: PROVE, NoRun => Off, 0;
    all_scope_prove: ALL, Prove => Files, 42;
    all_scope_run: ALL, Run => Files, 42;
    all_scope_no_run: ALL, NoRun => Off, 0;
    overlay_prove: OVERLAY, Prove => Directories, 19;
    overlay_run: OVERLAY, Run => Files, 42;
    overlay_no_run: OVERLAY, NoRun => Off, 0;
    overlay_off_prove: OVERLAY_OFF, Prove => Off, 0;
    overlay_off_run: OVERLAY_OFF, Run => Files, 42;
    overlay_off_no_run: OVERLAY_OFF, NoRun => Off, 0;
    table_off_prove: TABLE_OFF, Prove => Off, 0;
    table_off_run: TABLE_OFF, Run => Off, 0;
    table_off_no_run: TABLE_OFF, NoRun => Off, 0;
    true_prove: WatchConfig::Boolean(true), Prove => Legacy, 0;
    true_run: WatchConfig::Boolean(true), Run => Legacy, 0;
    true_no_run: WatchConfig::Boolean(true), NoRun => Off, 0;
}
