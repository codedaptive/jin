// codechi:test zut
use super::{unread_link, StorageRow};
use ccsrv_db::persistence_kit::TypedValue::{Null, Text};
use cjin_store::{Unread, UnreadKind};

#[test]
fn unread_link_names_the_readable_owner_and_keys_by_the_link() {
    for (scope, owner, name) in [
        (Text("test".into()), Text("owner".into()), "owner"),
        (Text("group".into()), Text("cargo:startup".into()), "the startup inputs of cargo"),
        (Null, Text("owner".into()), "the store's input sets"),
        (Text("test".into()), Null, "the store's input sets"),
    ] {
        let row = StorageRow::from_pairs([("scope", scope.clone()), ("owner", owner.clone()), ("key", Null)]);
        let met = unread_link(&row, "it has no key");
        let key = ["inputs", "input_links"].map(|part| Some(Text(part.into())));
        let key: Vec<_> = key.into_iter().chain([Some(scope), Some(owner), Some(Null)]).collect();
        assert_eq!(met.key, key, "{row:?}");
        assert_eq!(met.unread, Unread {
            kind: UnreadKind::InputRecord, name: name.into(), reason: "it has no key".into(),
        }, "{row:?}");
    }
}
