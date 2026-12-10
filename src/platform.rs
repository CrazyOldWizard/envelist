//! Copy that depends on the host platform. The design uses `⌘`; Windows shows
//! `Ctrl`. Bindings accept both modifiers either way.

pub const MOD: &str = if cfg!(target_os = "macos") {
    "⌘"
} else {
    "Ctrl"
};

pub const DELETE: &str = if cfg!(target_os = "macos") {
    "⌫"
} else {
    "Backspace"
};

/// Shortcut copy: `Ctrl+K` on Windows and Linux, `⌘+K` on macOS.
pub fn shortcut(key: &str) -> String {
    format!("{MOD}+{key}")
}
