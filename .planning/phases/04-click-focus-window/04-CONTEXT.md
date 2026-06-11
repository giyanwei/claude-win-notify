# Phase 4: Click-to-Focus Window Level - Context

**Gathered:** 2026-06-11
**Status:** Ready for planning

<domain>
## Phase Boundary

Clicking a Toast notification brings the correct terminal window to the foreground via Protocol activation. This is the core differentiator — the feature competitors explicitly don't support on Windows. Covers protocol URI handling, window activation with fallback chain, terminal type detection, and HWND acquisition strategy.

</domain>

<decisions>
## Implementation Decisions

### Toast → Protocol Activation
- **D-01:** Use Protocol URI launch (not COM callback). Toast XML adds `launch="claude-notify://focus?..."` attribute. Clicking Toast starts new process: `claude-win-notify.exe focus "claude-notify://focus?..."`.
- **D-02:** COM callback deferred to Phase 7 (requires custom AUMID registration). Protocol URI is simpler and already validated in Phase 1 spike.
- **D-03:** URI parameter format: `claude-notify://focus?pid={PID}&hwnd={HWND}&session={SESSION_ID}`. All three parameters included.

### Window Activation Fallback Chain (Spike + ShowWindow)
- **D-04:** Activation chain (in order):
  1. `IsIconic(hwnd)` → if minimized → `ShowWindow(hwnd, SW_RESTORE)`
  2. `SetForegroundWindow(hwnd)`
  3. If failed → `AttachThreadInput(current_thread, target_thread)` + `SetForegroundWindow(hwnd)`
  4. If still failed → `FlashWindow(hwnd)` (taskbar flash as last resort)
- **D-05:** This chain is OS-level and works for ALL windowed applications — not terminal-specific. Warp, Windows Terminal, cmd, VS Code, ConEmu, etc. all respond the same way.
- **D-06:** Protocol-activated process inherits foreground privilege from user's Toast click, so SetForegroundWindow should rarely fail.

### Terminal Type Detection (Process Name + Window Class)
- **D-07:** Detect terminal type using dual confirmation: process name match THEN window class name confirmation.
- **D-08:** Known terminal signatures:
  - Windows Terminal: process `WindowsTerminal.exe`, class `CASCADIA_HOSTING_WINDOW_CLASS`
  - Warp: process `warp.exe` (window class TBD by researcher)
  - Other: anything not matching above → generic terminal
- **D-09:** Detection is done at Hook time (when building Toast URI) and encoded as a hint in URI or log. Primary purpose: Phase 5 infrastructure + debug logging.
- **D-10:** Represent as `TerminalKind` enum: `WindowsTerminal`, `Warp`, `Other(String)`.

### HWND Acquisition Strategy (Dual-path)
- **D-11:** Hook time: traverse parent process chain from Claude Code's PID to find terminal window HWND. Encode both PID and HWND into protocol URI.
- **D-12:** Focus time: first attempt `SetForegroundWindow(hwnd)` directly. If HWND is invalid (IsWindow check fails), fall back to PID-based window enumeration via `EnumWindows`.
- **D-13:** PID → HWND enumeration: use `EnumWindows` + `GetWindowThreadProcessId` to find visible windows owned by the target PID.
- **D-14:** Parent process traversal at Hook time: use `CreateToolhelp32Snapshot` + `Process32First/Next` to walk up from Claude Code's process to the terminal process.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project Foundation
- `.planning/PROJECT.md` — Core value, constraints, tech decisions
- `.planning/REQUIREMENTS.md` — FOCUS-01, FOCUS-02, FOCUS-05, FOCUS-06, TECH-02 are Phase 4 requirements
- `.planning/ROADMAP.md` §Phase 4 — Success criteria (4 items)

### Phase 1 Spike Results (validated patterns to reuse)
- `spike/rust/src/main.rs` — SetForegroundWindow fallback chain implementation, Protocol URI parsing
- `spike/RESULTS.md` — All 4 focus scenarios PASS, strategy details

### Prior Phase Code (build upon)
- `src/main.rs:26-29` — `Commands::Focus { uri }` stub already exists, needs implementation
- `src/cli.rs:17-19` — Focus subcommand definition with URI parameter
- `src/toast.rs:44-55` — Toast XML template, needs `launch` attribute added
- `src/hook.rs:42-51` — `handle_stop()`: needs to acquire HWND/PID before showing toast
- `src/hook.rs:54-59` — `handle_notification()`: same HWND/PID acquisition needed

### Prior Phase Context
- `.planning/phases/02-hook-toast/02-CONTEXT.md` — D-09: Toast click action is "none" in Phase 2, Phase 4 adds protocol activation
- `.planning/phases/03-notification-types/03-CONTEXT.md` — Phase 3 decisions on Toast content structure

### External References
- Windows Toast XML schema — `launch` attribute documentation
- Win32 SetForegroundWindow restrictions and workarounds
- CreateToolhelp32Snapshot for process tree traversal

</canonical_refs>

<code_context>
## Existing Code Insights

### Integration Points
- `src/main.rs:26-29` — `Commands::Focus { uri: _ }` currently prints error and exits. This is the entry point for protocol activation handling.
- `src/toast.rs:44` — `build_toast_xml()` generates Toast XML. Needs a new `launch` parameter for protocol URI.
- `src/hook.rs:42-51` — `handle_stop()` calls `show_typed_toast()`. Needs to acquire terminal HWND/PID first and pass to toast.
- `Cargo.toml:16-23` — Already has `Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_System_Threading` features enabled.

### Reusable Patterns
- `windows` crate already imported with needed Win32 features
- Fire-and-forget model: `focus` subcommand starts, activates window, exits
- Error handling: exit(0) + log error (never disturb Claude Code workflow)

### New Modules Expected
- `src/focus.rs` — Protocol URI parsing + window activation logic (fallback chain)
- `src/window.rs` — HWND acquisition (EnumWindows, process tree traversal, terminal detection)

### Cargo.toml Changes Expected
- May need `Win32_System_Diagnostics_ToolHelp` for CreateToolhelp32Snapshot
- May need `url` crate for protocol URI parsing (was in spike)

</code_context>

<specifics>
## Specific Ideas

- URI parsing: use the `url` crate (validated in spike) to parse `claude-notify://focus?pid=1234&hwnd=5678&session=abc`
- HWND is platform-dependent size (usize on 64-bit) — encode as decimal in URI
- IsWindow(hwnd) check before attempting SetForegroundWindow — fast validation
- Process tree traversal: Claude Code → bash/shell → terminal. Usually 1-2 hops up.
- For "Other" terminals: just do SetForegroundWindow on whatever window the PID owns. No special handling needed.

</specifics>

<deferred>
## Deferred Ideas

- COM callback for Toast activation — deferred to Phase 7 (requires AUMID registration)
- Tab-level focus (UI Automation) — deferred to Phase 5
- Terminal-specific adaptations — deferred to Phase 5 (Phase 4 is OS-level only)
- Multiple windows from same terminal process — edge case, handle if reported

</deferred>

---

*Phase: 4-Click-to-Focus Window Level*
*Context gathered: 2026-06-11*
