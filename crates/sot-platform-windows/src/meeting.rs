//! Windowed-call suppression: detects running conferencing executables via a
//! process snapshot (no hooks, no network, no audio capture).
//!
//! The helper is deliberately conservative: any running known conferencing
//! process suppresses nudge surfaces, because a card popping over a client
//! call is far worse than a delayed nudge.

use core::mem::size_of;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};

/// Lowercase basenames treated as meeting/call applications.
pub const MEETING_PROCESS_NAMES: [&str; 5] = [
    "zoom.exe",
    "teams.exe",
    "ms-teams.exe",
    "webexmta.exe",
    "wemeetapp.exe",
];

/// Whether `name` (an image path or basename, any case) is a known
/// conferencing executable.
pub fn is_meeting_process_name(name: &str) -> bool {
    let base = name.rsplit(['\\', '/']).next().unwrap_or(name).trim();
    !base.is_empty()
        && MEETING_PROCESS_NAMES
            .iter()
            .any(|meeting| base.eq_ignore_ascii_case(meeting))
}

/// True when a known conferencing executable is currently running.
///
/// Returns `false` when the snapshot cannot be opened or enumerated, so a
/// failed query never suppresses nudges indefinitely.
pub fn meeting_app_running() -> bool {
    // SAFETY: CreateToolhelp32Snapshot takes no pointers; the returned handle
    // is checked by the Result and closed on every path below.
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return false;
    };
    let found = snapshot_has_meeting(snapshot);
    // SAFETY: `snapshot` came from CreateToolhelp32Snapshot and is closed once.
    let _ = unsafe { CloseHandle(snapshot) };
    found
}

fn snapshot_has_meeting(snapshot: HANDLE) -> bool {
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: `snapshot` is a valid snapshot handle; `entry` is a writable
    // PROCESSENTRY32W with dwSize set.
    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_err() {
        return false;
    }
    loop {
        let len = entry
            .szExeFile
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(entry.szExeFile.len());
        let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
        if is_meeting_process_name(&name) {
            return true;
        }
        // SAFETY: as above; Process32NextW reads the next entry into `entry`.
        if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meeting_names_match_case_insensitively_and_by_basename() {
        for name in [
            "zoom.exe",
            "Zoom.EXE",
            "teams.exe",
            "MS-TEAMS.exe",
            "ms-teams.exe",
            "webexmta.exe",
            "WebexMTA.EXE",
            "wemeetapp.exe",
            "WeMeetApp.exe",
            r"C:\Users\Ada\AppData\Local\Zoom\zoom.exe",
            r"C:\Program Files\WindowsApps\MicrosoftTeams\ms-teams.exe",
        ] {
            assert!(is_meeting_process_name(name), "{name}");
        }
    }

    #[test]
    fn non_meeting_names_are_rejected() {
        for name in [
            "",
            "   ",
            "chrome.exe",
            "msedge.exe",
            "discord.exe",
            "slack.exe",
            "zoom.exe.bak",
            "myzoom.exe",
            "teams",
            "teamspeak.exe",
            "stillontask.exe",
            r"C:\apps\zoom\zoombak.exe",
        ] {
            assert!(!is_meeting_process_name(name), "{name}");
        }
    }

    #[test]
    fn live_meeting_probe_never_panics() {
        let _ = meeting_app_running();
    }
}
