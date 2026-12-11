//! The points where the core calls back into the app that shows it (docs/ANDROID.md).
//!
//! The core keeps the data and the rules. An app keeps what only it can do: paint a theme, draw a
//! captcha, play a sound, ask the OS for a secret. Each of those is a hook here, with a no-op
//! default, so the core builds and its tests run with no app installed. The desktop app
//! (`src/hooks.rs`) and the Android app install their own at start.
//!
//! Hooks are added when a module that needs one moves into the core; `theme`, `app_locked` and
//! `call_device_key` came with `config`, `demo_name_style` with `overrides`.

use crate::config::{Backdrop, Density, Design};
use crate::model::{Id, NameStyle};
use std::sync::OnceLock;

/// The appearance choices `config::Settings::publish` hands to the app's theme: Appearance >
/// Design, Backdrop and Glass, and the accessibility switches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemePrefs {
    pub saturation: f32,
    pub dark_sidebar: bool,
    pub density: Density,
    pub design: Option<Design>,
    pub glass: f32,
    pub reduce_transparency: bool,
    pub backdrop: Backdrop,
}

/// What the core asks of the app. Every method has a default: a frontend that paints nothing and
/// has no lock installs no hooks at all.
pub trait Hooks: Send + Sync {
    /// New appearance choices: the app re-applies its theme.
    fn theme(&self, _prefs: &ThemePrefs) {}

    /// The app lock is on: a notification carries no sender and no text.
    fn app_locked(&self) -> bool {
        false
    }

    /// Settings > My Account > Call encryption changed.
    fn call_device_key(&self, _on: bool) {}

    /// Offline demo (`RUSTCORD_DEMO` > name fonts): the display-name style to draw on a fixed demo
    /// user. An app with no demo pages answers None, which keeps that user's real style.
    fn demo_name_style(&self, _user: Id) -> Option<NameStyle> {
        None
    }
}

static HOOKS: OnceLock<&'static dyn Hooks> = OnceLock::new();

/// Installs the app's hooks. Called once at start; a second call changes nothing.
pub fn install(hooks: &'static dyn Hooks) {
    let _ = HOOKS.set(hooks);
}

/// The appearance choices changed (`config::Settings::publish`).
pub(crate) fn theme(prefs: &ThemePrefs) {
    if let Some(h) = HOOKS.get() {
        h.theme(prefs);
    }
}

/// Whether the app lock is on.
pub fn app_locked() -> bool {
    HOOKS.get().is_some_and(|h| h.app_locked())
}

/// The call device key was switched on or off (`config::Settings::publish`).
pub(crate) fn call_device_key(on: bool) {
    if let Some(h) = HOOKS.get() {
        h.call_device_key(on);
    }
}

/// The demo name style of `user`, when the app's demo pages ask for one (`overrides::effective_for`).
pub(crate) fn demo_name_style(user: Id) -> Option<NameStyle> {
    HOOKS.get().and_then(|h| h.demo_name_style(user))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Plain;

    impl Hooks for Plain {}

    #[test]
    fn an_app_that_installs_nothing_is_never_locked_and_theme_changes_go_nowhere() {
        let plain = Plain;
        assert!(!plain.app_locked());
        plain.theme(&ThemePrefs {
            saturation: 0.5,
            dark_sidebar: true,
            density: Density::Compact,
            design: Some(Design::Rustcord),
            glass: 1.0,
            reduce_transparency: true,
            backdrop: Backdrop::Dusk,
        });
        plain.call_device_key(true);
        assert!(plain.demo_name_style(Id(1)).is_none());
    }
}
