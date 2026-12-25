use crate::scratch_ting::ScratchTing;

const READY: &str = r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##;

pub fn ready_ting(ting: &ScratchTing) {
    std::fs::write(ting.wrapper(), READY).unwrap();
}
