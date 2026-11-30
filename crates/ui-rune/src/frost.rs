//! Window chrome material.
//!
//! Rune's [`El::backdrop_blur`] and [`El::system_material`] replace the gpui
//! nested frost layer. The shell's titlebar is the one place that still asks
//! for the system material.

use rune::{El, SystemMaterial};

use crate::theme::Theme;

/// The sidebar / titlebar band treatment: the theme's surface, with a system material on macOS.
pub fn chrome_band(theme: &Theme, band: El) -> El {
    if theme.is_frost() {
        band.system_material(SystemMaterial::Popover)
            .fill(theme.surface)
    } else {
        band.fill(theme.surface)
    }
}
