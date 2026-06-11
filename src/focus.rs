use url::Url;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    FlashWindow, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindow,
    SetForegroundWindow, ShowWindow, SW_RESTORE,
};

use crate::log::log_error;
use crate::window::find_window_by_pid;

/// Handle a claude-notify:// protocol URI activation.
/// Parses the URI, resolves the target HWND, and activates the window.
/// Fire-and-forget: logs errors internally, never panics.
pub fn handle_focus(uri_str: &str) {
    let url = match Url::parse(uri_str) {
        Ok(u) => u,
        Err(e) => {
            log_error(&format!("Failed to parse focus URI '{}': {}", uri_str, e));
            return;
        }
    };

    // Extract query parameters
    let pid: u32 = url
        .query_pairs()
        .find(|(k, _)| k == "pid")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);

    let hwnd_value: isize = url
        .query_pairs()
        .find(|(k, _)| k == "hwnd")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);

    let hwnd_param = HWND(hwnd_value as *mut _);

    // HWND resolution strategy (D-12):
    // 1. If hwnd param is non-null and valid, use it directly
    // 2. Fallback: enumerate windows by PID
    let resolved_hwnd = if !hwnd_param.0.is_null() && unsafe { IsWindow(Some(hwnd_param)) }.as_bool() {
        hwnd_param
    } else if pid > 0 {
        match find_window_by_pid(pid) {
            Some(h) => h,
            None => {
                log_error(&format!(
                    "No window found for pid={} hwnd=0x{:X}",
                    pid, hwnd_value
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
}

/// 4-strategy window activation fallback chain (D-04).
fn focus_window(hwnd: HWND) -> bool {
    unsafe {
        // Step 1 (D-04.1): Restore if minimized (FOCUS-02)
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }

        // Step 2 (D-04.2): Direct SetForegroundWindow
        let _ = SetForegroundWindow(hwnd);
        std::thread::sleep(std::time::Duration::from_millis(50));
        if GetForegroundWindow() == hwnd {
            return true;
        }

        // Step 3 (D-04.3): AttachThreadInput + SetForegroundWindow
        let fg_hwnd = GetForegroundWindow();
        let fg_tid = GetWindowThreadProcessId(fg_hwnd, None);
        let our_tid = GetCurrentThreadId();
        let _ = AttachThreadInput(our_tid, fg_tid, true);
        let _ = SetForegroundWindow(hwnd);
        let _ = AttachThreadInput(our_tid, fg_tid, false);
        std::thread::sleep(std::time::Duration::from_millis(50));
        if GetForegroundWindow() == hwnd {
            return true;
        }

        // Step 4 (D-04.4): FlashWindow as last resort
        let _ = FlashWindow(hwnd, true);
        false
    }
}
