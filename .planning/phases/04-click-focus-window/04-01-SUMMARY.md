---
phase: 04-click-focus-window
plan: 01
subsystem: focus
tags: [win32, enumwindows, setforegroundwindow, protocol-uri, toolhelp32, hwnd]

# Dependency graph
requires:
  - phase: 02-hook-toast
    provides: "Toast notification system, Focus subcommand stub in main.rs"
  - phase: 01-tech-spike
    provides: "Validated EnumWindows + SetForegroundWindow patterns in spike/rust"
provides:
  - "window.rs: HWND acquisition via EnumWindows, parent process traversal, terminal type detection"
  - "focus.rs: Protocol URI parsing, 4-strategy window activation fallback chain"
  - "Focus subcommand fully wired in main.rs"
affects: [04-02-toast-protocol-integration, 04-03-verification, 05-tab-focus]

# Tech tracking
tech-stack:
  added: [url@2, Win32_System_Diagnostics_ToolHelp]
  patterns: [fire-and-forget focus activation, HWND dual-path resolution, parent process chain traversal]

key-files:
  created: [src/window.rs, src/focus.rs]
  modified: [Cargo.toml, Cargo.lock, src/main.rs]

key-decisions:
  - "Use windows::core::BOOL instead of Win32::Foundation::BOOL (windows-rs 0.62 API change)"
  - "FlashWindow as graceful last-resort (D-04) instead of aggressive Alt-key hack or minimize/restore from spike"
  - "10-hop parent traversal limit for process chain safety (T-04-04 mitigation)"

patterns-established:
  - "HWND dual-path resolution: validate direct HWND param first, fallback to PID enumeration"
  - "Fire-and-forget focus: log errors internally, never panic, always exit 0"
  - "EnumWindows callback with raw pointer via LPARAM for struct passing"

requirements-completed: [FOCUS-01, FOCUS-02, FOCUS-05, TECH-02]

# Metrics
duration: 10min
completed: 2026-06-12
---

# Phase 4 Plan 01: Window & Focus Core Modules Summary

**EnumWindows HWND acquisition + 4-strategy SetForegroundWindow activation chain with protocol URI parsing via url crate**

## Performance

- **Duration:** 10 min
- **Started:** 2026-06-11T17:25:19Z
- **Completed:** 2026-06-11T17:35:14Z
- **Tasks:** 3
- **Files modified:** 5

## Accomplishments
- Created window.rs with find_window_by_pid (EnumWindows), detect_terminal_kind (WindowsTerminal/Warp/Other), and find_terminal_hwnd (parent process chain traversal)
- Created focus.rs with handle_focus (URI parsing + HWND resolution) and focus_window (4-strategy activation: restore, SetForeground, AttachThread, FlashWindow)
- Wired Focus subcommand end-to-end: `claude-win-notify.exe focus "claude-notify://focus?pid=X&hwnd=Y&session=Z"` runs and exits 0

## Task Commits

Each task was committed atomically:

1. **Task 1: Update Cargo.toml and create window.rs module** - `d823a81` (feat)
2. **Task 2: Create focus.rs module (URI parsing + activation chain)** - `9ae102f` (feat)
3. **Task 3: Register modules in main.rs and verify compilation** - `968ea9c` (feat)

## Files Created/Modified
- `src/window.rs` - HWND acquisition, parent process traversal, terminal type detection
- `src/focus.rs` - Protocol URI parsing, 4-strategy window activation fallback chain
- `Cargo.toml` - Added url = "2" dependency, Win32_System_Diagnostics_ToolHelp feature
- `Cargo.lock` - Resolved url crate and transitive dependencies
- `src/main.rs` - Added mod focus/window declarations, wired Focus command handler

## Decisions Made
- Used `windows::core::BOOL` import path (windows-rs 0.62 moved BOOL from Win32::Foundation to windows_core)
- FlashWindow as last-resort strategy per D-04 decision (spike used aggressive Alt-key hack + minimize/restore which are user-hostile)
- IsWindow takes `Option<HWND>` in windows 0.62 API (adapted from spike's plain HWND)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed BOOL import path for windows-rs 0.62**
- **Found during:** Task 2 (compilation of window.rs with focus.rs)
- **Issue:** Plan referenced `windows::Win32::Foundation::BOOL` but windows-rs 0.62 exports BOOL from `windows::core::BOOL`
- **Fix:** Changed import to `use windows::core::BOOL`
- **Files modified:** src/window.rs
- **Verification:** cargo check passes
- **Committed in:** 9ae102f (Task 2 commit)

**2. [Rule 1 - Bug] Fixed IsWindow signature for windows-rs 0.62**
- **Found during:** Task 2 (compilation of focus.rs)
- **Issue:** `IsWindow(hwnd)` expects `Option<HWND>` in windows 0.62, not plain `HWND`
- **Fix:** Changed to `IsWindow(Some(hwnd_param))`
- **Files modified:** src/focus.rs
- **Verification:** cargo check passes
- **Committed in:** 9ae102f (Task 2 commit)

---

**Total deviations:** 2 auto-fixed (2 bugs from windows-rs 0.62 API differences vs spike)
**Impact on plan:** Both fixes necessary for compilation. No scope creep.

## Issues Encountered
None - plan executed as specified after adapting to windows-rs 0.62 API surface.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- window.rs and focus.rs are ready for integration in Plan 02 (Toast protocol activation)
- Plan 02 will add `launch` attribute to Toast XML and acquire HWND/PID at hook time
- Plan 03 will do end-to-end verification of the full click-to-focus flow

---
*Phase: 04-click-focus-window*
*Completed: 2026-06-12*
