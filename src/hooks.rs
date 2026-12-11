//! The desktop app's end of the core's hook layer (`rustcord_core::hooks`): the core calls these
//! when settings change, and they touch what only the window toolkit can.

use rustcord_core::hooks::{Hooks, ThemePrefs};
use rustcord_core::model::{Id, NameStyle};

struct Desktop;

impl Hooks for Desktop {
    fn theme(&self, p: &ThemePrefs) {
        crate::theme::set_saturation(p.saturation);
        crate::theme::set_dark_sidebar_default(p.dark_sidebar);
        crate::theme::set_density(p.density);
        crate::theme::set_design(p.design);
        crate::theme::set_glass(p.glass);
        crate::theme::set_reduce_transparency(p.reduce_transparency);
        crate::theme::set_backdrop(p.backdrop);
    }

    fn app_locked(&self) -> bool {
        crate::lock::locked()
    }

    fn call_device_key(&self, on: bool) {
        crate::voice::dave::set_device_key(on);
    }

    fn demo_name_style(&self, user: Id) -> Option<NameStyle> {
        crate::ui::cosmetics::name_fonts::demo_style(user)
    }
}

/// Installs the hooks: called at the very start of `main`, before the settings load.
pub fn install() {
    static DESKTOP: Desktop = Desktop;
    rustcord_core::hooks::install(&DESKTOP);
}
