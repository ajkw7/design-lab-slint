use window_vibrancy::{apply_vibrancy, clear_vibrancy, NSVisualEffectMaterial};

/// macOS has one blessed mechanism for this (an NSVisualEffectView behind
/// the window's content, i.e. "vibrancy") rather than Windows' generational
/// Mica/Acrylic/blur stack, so there's no fallback chain to try — one
/// call. `Sidebar` is used as the material because its translucency/
/// opacity balance reads closest to `Material::Regular` in the
/// presets (see src/model.rs), keeping the native and
/// Slint-rendered looks from feeling like two different apps.
pub(super) fn apply(window: &slint::Window, _dark: bool) -> bool {
    // Every call adds a view, also when the theme changes.
    let _ = clear_vibrancy(window.window_handle());
    apply_vibrancy(
        window.window_handle(),
        NSVisualEffectMaterial::Sidebar,
        None,
        Some(20.0),
    )
    .is_ok()
}
