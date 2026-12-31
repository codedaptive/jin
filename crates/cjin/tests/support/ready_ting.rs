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

const READY_CMD: &str = concat!(
    "@echo off\r\n",
    "if \"%~1\"==\"--version\" goto version\r\n",
    "if \"%~1\"==\"status\" goto status\r\n",
    "if \"%~1\"==\"tests\" goto tests\r\n",
    "if \"%~1\"==\"affected\" goto affected\r\n",
    "exit /b 2\r\n",
    ":version\r\n",
    "echo 1.0.1 (fixture)\r\n",
    "exit /b 0\r\n",
    ":status\r\n",
    "set \"top=%~3\"\r\n",
    r#"echo {"initialized":true,"projectPath":"%top:\=\\%","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "\r\n",
    "exit /b 0\r\n",
    ":tests\r\n",
    r#"echo {"tests":[]}"#, "\r\n",
    "exit /b 0\r\n",
    ":affected\r\n",
    "more >nul\r\n",
    r#"echo {"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}"#, "\r\n",
    "exit /b 0\r\n",
);

pub fn ready_ting(ting: &ScratchTing) {
    ting.write_wrapper(READY, READY_CMD);
}
