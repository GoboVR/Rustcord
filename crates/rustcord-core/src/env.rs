//! The environment switches the core reads. The frontend keeps its own (window, tray, updater).

/// Offline mode (`RUSTCORD_OFFLINE=1`): demo data, no network. `0` or unset means off.
pub fn offline_mode() -> bool {
    std::env::var_os("RUSTCORD_OFFLINE").is_some_and(|v| v != "0")
}
