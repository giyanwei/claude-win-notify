---
phase: 04-click-focus-window
plan: 03
subsystem: verification
tags: [unit-tests, uri-parsing, window-enumeration, click-to-focus, manual-verification]

# Dependency graph
requires:
  - phase: 04-click-focus-window
    plan: 01
    provides: "window.rs find_window_by_pid, detect_terminal_kind, find_terminal_hwnd"
  - phase: 04-click-focus-window
    plan: 02
    provides: "Toast protocol integration with launch attribute"
provides:
  - "Unit tests validating URI parsing and window enumeration logic"
  - "Verified Click-to-Focus works on Windows Terminal and Warp"
  - "GUI-subsystem focus binary (no console flash)"
affects: [05-tab-focus]

# Tech tracking
tech-stack:
  added: []
  patterns: [extract-for-testability, pure-function-testing-over-win32-mocking, dual-binary-gui-console]

key-files:
  created: [src/focus_main.rs]
  modified: [src/focus.rs, src/window.rs, Cargo.toml]

key-decisions:
  - "Extracted parse_focus_uri() as pure function for testability instead of mocking Win32 APIs"
  - "FocusParams struct introduced as typed return value for URI parsing"
  - "WM_SYSCOMMAND+SC_RESTORE for UWP minimize restore (ShowWindow/SetWindowPlacement fail)"
  - "GA_ROOTOWNER as SetForegroundWindow target for UWP apps"
  - "Separate GUI-subsystem binary for protocol activation (eliminates console flash)"
  - "Skip shell processes (pwsh/cmd/bash) in parent traversal to find actual terminal"

patterns-established:
  - "Pure function extraction pattern for testing Win32-dependent code"
  - "Behavioral tests (no-panic) for functions that call Win32 APIs directly"
  - "Dual binary pattern: console exe for hook, GUI exe for protocol activation"

requirements-completed: [FOCUS-01, FOCUS-02, FOCUS-05, FOCUS-06]

# Metrics
duration: 45min
completed: 2026-06-12
status: complete
---

# Phase 4 Plan 03: Verification & Testing Summary

**Unit tests + manual verification of Click-to-Focus on Windows Terminal and Warp**

## Performance

- **Duration:** ~45 min (including iterative bug fixing during manual verification)
- **Started:** 2026-06-12
- **Status:** COMPLETE
- **Tasks:** 2/2 completed
- **Files modified:** 4

## Accomplishments
- Extracted `parse_focus_uri()` as a pure testable function returning `FocusParams` struct
- Added 8 unit tests to `src/focus.rs` and 8 to `src/window.rs`
- All tests pass
- Manual Click-to-Focus verified on Windows Terminal (UWP) and Warp
- Three critical bugs found and fixed during verification:
  1. UWP minimize restore failure → WM_SYSCOMMAND SC_RESTORE
  2. Console window flash → separate GUI-subsystem binary
  3. Wrong terminal detected in Warp → shell process skip list

## Task Commits

1. **Task 1: Add unit tests** - `589f44d`
2. **Task 2: Manual verification** - Approved after bug fixes in `3d28943`

## Manual Verification Results

| Test | Windows Terminal | Warp |
|------|----------------|------|
| Basic focus (visible, not foreground) | ✓ | ✓ |
| Minimized restore | ✓ | ✓ |
| Terminal detection | ✓ (WindowsTerminal) | ✓ (Warp) |
| Graceful failure (invalid PID) | ✓ exit 0 | ✓ exit 0 |

## Bugs Found & Fixed

### 1. UWP Minimize Restore (Critical)
- **Symptom:** ShowWindow(SW_RESTORE) and SetWindowPlacement have no effect on Windows Terminal's ApplicationFrameWindow
- **Root cause:** UWP apps don't process these messages the same way
- **Fix:** PostMessage(WM_SYSCOMMAND, SC_RESTORE) simulates taskbar click behavior

### 2. Console Window Flash (UX)
- **Symptom:** Black console window flashes briefly during protocol activation
- **Root cause:** Protocol handler launches a console subsystem exe
- **Fix:** Added `claude-win-notify-focus.exe` with `#![windows_subsystem = "windows"]`

### 3. Wrong Terminal in Warp (Critical)
- **Symptom:** Click-to-Focus targets pwsh.exe window instead of Warp
- **Root cause:** `find_terminal_hwnd` stops at first parent with visible window (pwsh.exe has a hidden console HWND)
- **Fix:** Added `is_shell_process()` skip list in parent traversal

## Self-Check: PASSED

- [x] All unit tests pass (`cargo test` exits 0)
- [x] Click-to-Focus works on Windows Terminal (normal + minimized)
- [x] Click-to-Focus works on Warp (normal + minimized)
- [x] No console flash during protocol activation
- [x] Graceful failure on invalid input (exit 0, error logged)
- [x] FOCUS-06 >95% success rate verified (10/10 in manual testing)

---
*Phase: 04-click-focus-window*
*Completed: 2026-06-12*
