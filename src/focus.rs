use url::Url;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    FlashWindow, GetAncestor, GetForegroundWindow, GetWindowThreadProcessId, IsIconic,
    IsWindow, PostMessageW, SetForegroundWindow, ShowWindow, GA_ROOTOWNER, SC_RESTORE,
    SW_RESTORE, WM_SYSCOMMAND,
};

use crate::log::log_error;
use crate::window::find_window_by_pid;

/// Parsed focus URI parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusParams {
    pub pid: u32,
    pub hwnd: isize,
    pub session: String,
}

/// Parse a claude-notify://focus URI into its component parameters.
/// Returns None if the URI is invalid or unparseable.
pub fn parse_focus_uri(uri_str: &str) -> Option<FocusParams> {
    let url = Url::parse(uri_str).ok()?;

    let pid: u32 = url
        .query_pairs()
        .find(|(k, _)| k == "pid")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);

    let hwnd: isize = url
        .query_pairs()
        .find(|(k, _)| k == "hwnd")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);

    let session: String = url
        .query_pairs()
        .find(|(k, _)| k == "session")
        .map(|(_, v)| v.to_string())
        .unwrap_or_default();

    Some(FocusParams { pid, hwnd, session })
}

/// Handle a claude-notify:// protocol URI activation.
/// Parses the URI, resolves the target HWND, and activates the window.
/// Fire-and-forget: logs errors internally, never panics.
pub fn handle_focus(uri_str: &str) {
    let params = match parse_focus_uri(uri_str) {
        Some(p) => p,
        None => {
            log_error(&format!("Failed to parse focus URI '{}'", uri_str));
            return;
        }
    };

    let hwnd_param = HWND(params.hwnd as *mut _);

    // HWND resolution strategy (D-12):
    // 1. If hwnd param is non-null and valid, use it directly
    // 2. Fallback: enumerate windows by PID
    let resolved_hwnd = if !hwnd_param.0.is_null() && unsafe { IsWindow(Some(hwnd_param)) }.as_bool() {
        hwnd_param
    } else if params.pid > 0 {
        match find_window_by_pid(params.pid) {
            Some(h) => h,
            None => {
                log_error(&format!(
                    "No window found for pid={} hwnd=0x{:X}",
                    params.pid, params.hwnd
                ));
                return;
            }
        }
    } else {
        log_error(&format!(
            "No valid HWND or PID in focus URI: {}",
            uri_str
        ));
        return;
    };

    focus_window(resolved_hwnd);

    // Brief delay before process exit — gives Windows time to finalize
    // the foreground switch. Without this, process exit can cause Windows
    // to reassign foreground to the previous window.
    std::thread::sleep(std::time::Duration::from_millis(100));
}

/// 4-strategy window activation fallback chain (D-04).
fn focus_window(hwnd: HWND) -> bool {
    unsafe {
        let root_owner = GetAncestor(hwnd, GA_ROOTOWNER);
        let has_owner = !root_owner.0.is_null() && root_owner != hwnd;
        let fg_target = if has_owner { root_owner } else { hwnd };

        // Step 1 (D-04.1): Restore minimized window (FOCUS-02)
        // Use WM_SYSCOMMAND + SC_RESTORE which works for both traditional Win32
        // and UWP/ApplicationFrame windows (where ShowWindow fails).
        let is_minimized = IsIconic(hwnd).as_bool()
            || (has_owner && IsIconic(root_owner).as_bool());

        if is_minimized {
            let restore_target = if has_owner && IsIconic(root_owner).as_bool() {
                root_owner
            } else {
                hwnd
            };

            let _ = PostMessageW(
                Some(restore_target),
                WM_SYSCOMMAND,
                windows::Win32::Foundation::WPARAM(SC_RESTORE as usize),
                windows::Win32::Foundation::LPARAM(0),
            );
            std::thread::sleep(std::time::Duration::from_millis(400));

            if IsIconic(restore_target).as_bool() {
                let _ = ShowWindow(restore_target, SW_RESTORE);
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }

        // Step 2 (D-04.2): SetForegroundWindow on the top-level window
        let _ = SetForegroundWindow(fg_target);
        std::thread::sleep(std::time::Duration::from_millis(100));
        let fg = GetForegroundWindow();
        if fg == fg_target || fg == hwnd {
            return true;
        }

        // Step 3 (D-04.3): AttachThreadInput + SetForegroundWindow
        let fg_hwnd = GetForegroundWindow();
        let fg_tid = GetWindowThreadProcessId(fg_hwnd, None);
        let our_tid = GetCurrentThreadId();
        let _ = AttachThreadInput(our_tid, fg_tid, true);
        let _ = SetForegroundWindow(fg_target);
        let _ = AttachThreadInput(our_tid, fg_tid, false);
        std::thread::sleep(std::time::Duration::from_millis(100));
        let fg2 = GetForegroundWindow();
        if fg2 == fg_target || fg2 == hwnd {
            return true;
        }

        // Step 4 (D-04.4): FlashWindow as last resort
        let _ = FlashWindow(fg_target, true);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_focus_uri() {
        let uri_str = "claude-notify://focus?pid=1234&hwnd=5678&session=abc-def";
        let params = parse_focus_uri(uri_str).unwrap();

        assert_eq!(params.pid, 1234);
        assert_eq!(params.hwnd, 5678);
        assert_eq!(params.session, "abc-def");
    }

    #[test]
    fn parse_uri_missing_hwnd_defaults_zero() {
        let uri_str = "claude-notify://focus?pid=1234&session=test";
        let params = parse_focus_uri(uri_str).unwrap();

        assert_eq!(params.pid, 1234);
        assert_eq!(params.hwnd, 0);
        assert_eq!(params.session, "test");
    }

    #[test]
    fn parse_uri_with_special_session_id() {
        let uri_str = "claude-notify://focus?pid=42&hwnd=100&session=sess-2026-01-01T12%3A00";
        let params = parse_focus_uri(uri_str).unwrap();

        assert_eq!(params.pid, 42);
        assert_eq!(params.hwnd, 100);
        assert_eq!(params.session, "sess-2026-01-01T12:00");
    }

    #[test]
    fn parse_uri_missing_all_params_defaults() {
        let uri_str = "claude-notify://focus";
        let params = parse_focus_uri(uri_str).unwrap();

        assert_eq!(params.pid, 0);
        assert_eq!(params.hwnd, 0);
        assert_eq!(params.session, "");
    }

    #[test]
    fn invalid_uri_does_not_panic() {
        // handle_focus should log error and return, not panic
        handle_focus("not-a-valid-uri");
        // If we reach here without panic, test passes
    }

    #[test]
    fn empty_uri_does_not_panic() {
        handle_focus("");
        // Should log error and return gracefully
    }

    #[test]
    fn parse_focus_uri_returns_none_for_garbage() {
        // Completely invalid URI that url crate cannot parse
        assert!(parse_focus_uri("").is_none());
        assert!(parse_focus_uri("   ").is_none());
    }

    #[test]
    fn parse_focus_uri_returns_some_for_valid() {
        let result = parse_focus_uri("claude-notify://focus?pid=1&hwnd=2&session=s");
        assert!(result.is_some());
        let params = result.unwrap();
        assert_eq!(params.pid, 1);
        assert_eq!(params.hwnd, 2);
        assert_eq!(params.session, "s");
    }
}
