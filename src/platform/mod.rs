//! Native OS backdrop integration, for the "Native" backdrop.
//!
//! `apply_native_backdrop` never panics and never needs the caller to
//! check anything platform-specific: on any failure (unsupported OS
//! version, no compositor, API error) it returns `false` and the caller
//! keeps the scenes Slint paints (`ui/components/scene.slint`).

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

/// Attempts a real, OS-compositor-driven backdrop behind `window`.
/// Returns `true` only if one was actually applied — the caller should
/// then make the Slint-painted background fully transparent so the
/// native material is what's visible, not painted over.
pub fn apply_native_backdrop(window: &slint::Window, dark: bool) -> bool {
    #[cfg(target_os = "windows")]
    {
        windows::apply(window, dark)
    }
    #[cfg(target_os = "macos")]
    {
        macos::apply(window, dark)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        linux::apply(window, dark)
    }
}
