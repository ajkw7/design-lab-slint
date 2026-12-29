use window_vibrancy::{apply_acrylic, apply_blur, apply_mica};

/// Windows backdrop fallback chain, newest/best effect first: Mica
/// (Windows 11 22H2+, via `DWMWA_SYSTEMBACKDROP_TYPE`) -> Acrylic
/// (Windows 10 1809+, via the undocumented `SetWindowCompositionAttribute`)
/// -> classic blur-behind (Windows 7, Windows 10). Each `apply_*` call
/// checks the running OS version itself and returns `Err` if unsupported,
/// so trying them in order and taking the first success is the entire
/// fallback — no manual `GetVersionEx`/build-number sniffing needed here.
pub(super) fn apply(window: &slint::Window, dark: bool) -> bool {
    let handle = window.window_handle();
    let tint = Some(tint(dark));
    apply_mica(handle.clone(), Some(dark)).is_ok()
        || apply_acrylic(handle.clone(), tint).is_ok()
        || apply_blur(handle, tint).is_ok()
}

/// What Acrylic and blur-behind mix into the backdrop (RGBA). Mica follows
/// the theme by itself.
fn tint(dark: bool) -> (u8, u8, u8, u8) {
    if dark {
        (18, 18, 18, 125)
    } else {
        (243, 243, 243, 125)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{alpha, over, rgb, App, Color, Message};

    #[test]
    fn text_is_readable_on_the_tint_of_either_theme() {
        let mut app = App::new();
        for _ in 0..2 {
            let (r, g, b, a) = tint(app.dark);
            let tint = alpha(Color::from_rgb8(r, g, b), f32::from(a) / 255.0);
            // On a middle grey desktop.
            let backdrop = over(tint, rgb(0x808080));
            assert!(app.ink().relative_contrast(backdrop) >= 4.5);
            app.update(Message::ToggleTheme);
        }
    }
}
