---
phase: 04-click-focus-window
plan: 02
subsystem: toast-protocol-integration
tags: [protocol-uri, launch-attribute, hwnd-acquisition, hook-pipeline, click-to-focus]

# Dependency graph
requires:
  - phase: 04-click-focus-window
    plan: 01
    provides: "window.rs find_terminal_hwnd API, focus.rs protocol activation"
provides:
  - "Toast XML includes launch attribute with protocol URI for Click-to-Focus"
  - "Hook handler acquires terminal HWND/PID and constructs URI at notification time"
  - "End-to-end pipeline: hook -> HWND acquisition -> URI construction -> toast with launch attribute"
affects: [04-03-verification, 05-tab-focus]

# Tech tracking
tech-stack:
  added: []
  patterns: [protocol-activation-via-toast-launch-attribute, graceful-degradation-on-hwnd-miss]

key-files:
  created: []
  modified: [src/toast.rs, src/hook.rs, src/lib.rs]

key-decisions:
  - "escape_xml() applied to URI in launch attribute to prevent XML injection (T-04-05)"
  - "activationType=protocol tells Windows to handle click as protocol URI activation"
  - "Graceful degradation: if find_terminal_hwnd() returns None, toast shows without click-to-focus"

patterns-established:
  - "launch_uri as Option<&str> parameter threaded through toast pipeline"
  - "build_launch_uri() centralizes URI construction in hook.rs"

requirements-completed: [FOCUS-01, FOCUS-05, FOCUS-06, TECH-02]

# Metrics
duration: 4min
completed: 2026-06-12
---

# Phase 4 Plan 02: Toast Protocol Integration Summary

**Hook acquires terminal HWND/PID via parent process traversal, constructs protocol URI, and embeds it in Toast XML launch attribute for Click-to-Focus activation**

## Performance

- **Duration:** 4 min
- **Started:** 2026-06-12T01:39:38Z
- **Completed:** 2026-06-12T01:43:26Z
- **Tasks:** 2
- **Files modified:** 3

## Accomplishments
- Modified toast.rs to accept optional launch_uri parameter in build_toast_xml (7th param) and show_typed_toast (4th param)
- Toast XML conditionally includes `launch="..." activationType="protocol"` attribute when URI provided
- Added build_launch_uri() helper in hook.rs that calls find_terminal_hwnd() and formats protocol URI
- Both handle_stop and handle_notification now pass the launch URI through to toast display
- Added 2 new tests: xml_contains_launch_uri_when_provided, xml_no_launch_attr_when_none
- All 61 tests pass (33 lib + 7 integration + 21 notification_types)

## Task Commits

Each task was committed atomically:

1. **Task 1: Update toast.rs to accept and embed launch URI** - `353893d` (feat)
2. **Task 2: Update hook.rs to acquire HWND/PID and pass launch URI** - `afdd66e` (feat)

## Files Created/Modified
- `src/toast.rs` - Added launch_uri parameter to build_toast_xml, show_typed_toast, show_toast; escape_xml applied to URI
- `src/hook.rs` - Added build_launch_uri() helper, updated handle_stop/handle_notification to pass URI
- `src/lib.rs` - Registered window and focus modules (Rule 3 fix from Plan 01 gap)

## Decisions Made
- escape_xml() applied to URI before embedding in XML attribute (mitigates T-04-05 injection)
- activationType="protocol" attribute tells Windows to handle the URI via protocol handler
- Graceful degradation pattern: None launch_uri produces toast without launch attribute (no crash)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Added window and focus modules to lib.rs**
- **Found during:** Task 2 (cargo build --release failed)
- **Issue:** Plan 01 registered window.rs and focus.rs in main.rs but not in lib.rs; `crate::window::find_terminal_hwnd()` unresolvable from lib context
- **Fix:** Added `pub mod focus;` and `pub mod window;` to src/lib.rs
- **Files modified:** src/lib.rs
- **Verification:** cargo build --release succeeds
- **Committed in:** afdd66e (Task 2 commit)

---

**Total deviations:** 1 auto-fixed (blocking build issue from Plan 01 module registration gap)
**Impact on plan:** Necessary for compilation. No scope creep.

## Issues Encountered
None beyond the lib.rs module registration gap.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Full Click-to-Focus pipeline is wired: hook -> find_terminal_hwnd -> URI -> toast launch attribute
- Plan 03 will do end-to-end verification of the complete click-to-focus flow
- Clicking a toast should now invoke `claude-win-notify.exe focus "claude-notify://focus?..."` via protocol activation

## Self-Check: PASSED

- [x] src/toast.rs exists and contains `launch_uri: Option<&str>` parameter
- [x] src/hook.rs exists and contains `build_launch_uri` function
- [x] src/lib.rs exists and contains `pub mod window;` and `pub mod focus;`
- [x] Commit 353893d exists
- [x] Commit afdd66e exists
- [x] cargo build --release succeeds
- [x] cargo test passes all 61 tests

---
*Phase: 04-click-focus-window*
*Completed: 2026-06-12*
