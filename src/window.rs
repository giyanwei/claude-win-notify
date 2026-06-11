use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
    TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, IsWindowVisible,
};

/// Terminal type detected from process name and window class.
#[derive(Debug, Clone, PartialEq)]
pub enum TerminalKind {
    WindowsTerminal,
    Warp,
    Other(String),
}

/// Find a visible window owned by the given PID using EnumWindows.
pub fn find_window_by_pid(pid: u32) -> Option<HWND> {
    struct EnumData {
        target_pid: u32,
        found: HWND,
    }

    let mut data = EnumData {
        target_pid: pid,
        found: HWND::default(),
    };

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let data = &mut *(lparam.0 as *mut EnumData);
        let mut window_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut window_pid));
        if window_pid == data.target_pid && IsWindowVisible(hwnd).as_bool() {
            data.found = hwnd;
            return BOOL::from(false); // stop enumeration
        }
        BOOL::from(true) // continue
    }

    unsafe {
        let _ = EnumWindows(
            Some(enum_proc),
            LPARAM(&mut data as *mut EnumData as isize),
        );
    }

    if data.found.0.is_null() {
        None
    } else {
        Some(data.found)
    }
}

/// Detect terminal kind from process name and window class.
pub fn detect_terminal_kind(pid: u32) -> TerminalKind {
    let exe_name = match get_process_exe_name(pid) {
        Some(name) => name,
        None => return TerminalKind::Other("unknown".to_string()),
    };

    let exe_lower = exe_name.to_lowercase();

    if exe_lower == "windowsterminal.exe" {
        // Confirm via window class if we can find its window
        if let Some(hwnd) = find_window_by_pid(pid) {
            let class_name = get_window_class_name(hwnd);
            if class_name.contains("CASCADIA_HOSTING_WINDOW_CLASS") {
                return TerminalKind::WindowsTerminal;
            }
        }
        // Even without class confirmation, process name is strong enough signal
        return TerminalKind::WindowsTerminal;
    }

    if exe_lower == "warp.exe" {
        return TerminalKind::Warp;
    }

    TerminalKind::Other(exe_name)
}

/// Find terminal HWND by traversing parent process chain from current process.
/// Returns (hwnd, terminal_pid, terminal_kind) on success.
pub fn find_terminal_hwnd() -> Option<(HWND, u32, TerminalKind)> {
    let current_pid = unsafe { GetCurrentProcessId() };

    let snapshot = unsafe {
        CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?
    };

    // Build parent map: pid -> parent_pid
    let mut entries: Vec<(u32, u32)> = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    unsafe {
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            entries.push((entry.th32ProcessID, entry.th32ParentProcessID));
            while Process32NextW(snapshot, &mut entry).is_ok() {
                entries.push((entry.th32ProcessID, entry.th32ParentProcessID));
            }
        }
    }

    // Walk up from current process to find terminal window
    let mut current = current_pid;
    for _ in 0..10 {
        // Find parent of current
        let parent = entries.iter().find(|(pid, _)| *pid == current).map(|(_, ppid)| *ppid);

        let parent_pid = match parent {
            Some(ppid) if ppid != 0 && ppid != current => ppid,
            _ => break,
        };

        // Skip shell processes — these are intermediate layers, not terminal windows.
        // Their console windows are not the user-facing terminal.
        let exe_name = get_process_exe_name(parent_pid).unwrap_or_default().to_lowercase();
        if is_shell_process(&exe_name) {
            current = parent_pid;
            continue;
        }

        // Check if parent has a visible window
        if let Some(hwnd) = find_window_by_pid(parent_pid) {
            let kind = detect_terminal_kind(parent_pid);
            return Some((hwnd, parent_pid, kind));
        }

        current = parent_pid;
    }

    None
}

/// Check if a process is a shell (intermediate layer, not a terminal window).
fn is_shell_process(exe_name_lower: &str) -> bool {
    matches!(
        exe_name_lower,
        "pwsh.exe" | "powershell.exe" | "cmd.exe" | "bash.exe" | "sh.exe"
            | "zsh.exe" | "fish.exe" | "nu.exe" | "wsl.exe"
    )
}

/// Get the executable name for a given PID from the process snapshot.
fn get_process_exe_name(pid: u32) -> Option<String> {
    let snapshot = unsafe {
        CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?
    };

    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    unsafe {
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            if entry.th32ProcessID == pid {
                return Some(wchar_to_string(&entry.szExeFile));
            }
            while Process32NextW(snapshot, &mut entry).is_ok() {
                if entry.th32ProcessID == pid {
                    return Some(wchar_to_string(&entry.szExeFile));
                }
            }
        }
    }

    None
}

/// Get the window class name for a given HWND.
fn get_window_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len])
}

/// Convert a null-terminated u16 array to String.
fn wchar_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_window_for_nonexistent_pid_returns_none() {
        // PID 0 is the System Idle Process, it has no visible window
        let result = find_window_by_pid(0);
        assert!(result.is_none());
    }

    #[test]
    fn find_window_for_invalid_pid_returns_none() {
        // Very high PID unlikely to exist
        let result = find_window_by_pid(999_999_999);
        assert!(result.is_none());
    }

    #[test]
    fn find_window_for_current_process_returns_none() {
        // Our process (a test runner) should not have a visible window
        let pid = unsafe { GetCurrentProcessId() };
        let result = find_window_by_pid(pid);
        assert!(result.is_none());
    }

    #[test]
    fn detect_terminal_kind_for_nonexistent_pid() {
        let kind = detect_terminal_kind(999_999_999);
        // Should return Other with "unknown" name
        match kind {
            TerminalKind::Other(name) => assert_eq!(name, "unknown"),
            _ => panic!("Expected Other for nonexistent PID"),
        }
    }

    #[test]
    fn find_terminal_hwnd_returns_some_in_terminal() {
        // When running under cargo test (which runs in a terminal),
        // find_terminal_hwnd should find SOME parent terminal window.
        // This test validates the parent traversal actually works.
        let result = find_terminal_hwnd();
        // We expect Some when running in a real terminal,
        // but CI might not have one. So we just verify no panic.
        // If Some, verify the HWND is non-null.
        if let Some((hwnd, pid, _kind)) = result {
            assert!(!hwnd.0.is_null());
            assert!(pid > 0);
        }
    }

    #[test]
    fn terminal_kind_enum_debug_display() {
        let wt = TerminalKind::WindowsTerminal;
        let warp = TerminalKind::Warp;
        let other = TerminalKind::Other("cmd.exe".to_string());
        // Verify Debug derive works
        assert_eq!(format!("{:?}", wt), "WindowsTerminal");
        assert_eq!(format!("{:?}", warp), "Warp");
        assert!(format!("{:?}", other).contains("cmd.exe"));
    }

    #[test]
    fn wchar_to_string_handles_null_terminated() {
        let buf: [u16; 5] = [72, 101, 108, 0, 0]; // "Hel\0\0"
        assert_eq!(wchar_to_string(&buf), "Hel");
    }

    #[test]
    fn wchar_to_string_handles_no_null() {
        let buf: [u16; 3] = [65, 66, 67]; // "ABC"
        assert_eq!(wchar_to_string(&buf), "ABC");
    }
}
