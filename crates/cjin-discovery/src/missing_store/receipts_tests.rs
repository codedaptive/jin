// codechi:test zut
use super::MissingStore;
use cjin_store::{CallerEnv, CallerEnvValue, Receipt, Receipts, Unusable};
use store_memory::Memory;

#[test]
fn save_receipt_with_caller_env() {
    for (case, latched) in [("ready", false), ("latched", true)] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        let receipt = Receipt::new("core".into(), "zut".into(), "code".into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
        let env = CallerEnv::from([("MODE".into(), CallerEnvValue::Digest("digest".into()))]);
        let id = store.save_receipt_with_caller_env(&receipt, &env).unwrap();
        if latched {
            assert_eq!(id, "", "{case}");
            assert_eq!(memory.latest_receipt("core", "zut").unwrap(), None, "{case}");
        } else {
            assert_eq!(memory.caller_env_of_receipt(&id), Ok(Some(CallerEnv::from([("MODE".into(), CallerEnvValue::Digest("digest".into()))]))), "{case}");
        }
    }
}
