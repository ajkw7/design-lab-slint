//! What this app does differently from its siblings.

use crate::model::{layer_alpha, tinted_fill, App, Backdrop, Color, GlassStyle};

/// The directory for saved styles.
pub const NAME: &str = "design-lab-slint";

/// Slint blurs a backdrop without changing its saturation.
pub const SATURATE: f32 = 1.0;

/// A Slint drop shadow shows through a translucent fill, and is as
/// translucent as that fill.
pub const SHADOW_UNDER_FILL: bool = true;

pub const BACKDROPS: [(Backdrop, &str); 5] = [
    (Backdrop::Cards, "Cards"),
    (Backdrop::Orbs, "Orbs"),
    (Backdrop::Stripes, "Stripes"),
    (Backdrop::Solid, "Solid"),
    (Backdrop::Native, "Native"),
];

pub const EXPORTS: [&str; 3] = ["Copy as Slint", "CSS", "JSON"];

/// The text of the export with this index in [`EXPORTS`].
pub fn export(app: &App, index: usize) -> String {
    let (text, _) = app.panel_text();
    match index {
        0 => to_slint(app.custom, text),
        1 => app.custom.to_css(text),
        _ => app.custom.to_json(text),
    }
}

fn hex(c: Color) -> String {
    let [r, g, b, a] = c.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}

/// The painted result as a Slint component.
fn to_slint(style: GlassStyle, text: Color) -> String {
    let fill = tinted_fill(style);
    let mut layer = fill;
    let mut under = String::new();
    let mut blur = String::new();
    if style.backdrop_blur > 0.0 {
        blur = format!("backdrop-blur: {:.1}px;", style.backdrop_blur);
    }
    if style.emboss > 0.0 {
        // One shadow per rectangle, so the emboss needs a second one. The two
        // share the opacity of the fill.
        layer.a = layer_alpha(fill.a);
        under = format!(
            "    Rectangle {{\n        background: {};\n        border-radius: {:.1}px;\n        drop-shadow-color: {};\n        drop-shadow-offset-x: {:.1}px;\n        drop-shadow-offset-y: {:.1}px;\n        drop-shadow-blur: {:.1}px;\n{}    }}\n",
            hex(layer),
            style.radius,
            hex(Color { a: style.emboss, ..Color::WHITE }),
            -style.shadow_x,
            -style.shadow_y,
            style.shadow_blur,
            if blur.is_empty() { String::new() } else { format!("        {}\n", std::mem::take(&mut blur)) },
        );
    }
    format!(
        "export component Surface inherits Rectangle {{\n    // For the text on it.\n    out property <color> ink: {};\n{under}    Rectangle {{\n        background: {};\n        border-color: {};\n        border-width: {:.1}px;\n        border-radius: {:.1}px;\n        drop-shadow-color: {};\n        drop-shadow-offset-x: {:.1}px;\n        drop-shadow-offset-y: {:.1}px;\n        drop-shadow-blur: {:.1}px;\n{}    }}\n    @children\n}}\n",
        hex(text),
        hex(layer),
        hex(style.border),
        style.border_w,
        style.radius,
        hex(style.shadow),
        style.shadow_x,
        style.shadow_y,
        style.shadow_blur,
        if blur.is_empty() { String::new() } else { format!("        {blur}\n") },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Material, Message, Param};

    // The fixtures are the exported text itself, so building the tests
    // proves that it compiles.
    slint::slint! {
        #[edition = "1.19"]
        import { Surface as Glass } from "../tests/fixtures/glass.slint";
        import { Surface as Embossed } from "../tests/fixtures/embossed.slint";
        export component Fixtures inherits Window {
            Glass { Text { color: parent.ink; } }
            Embossed { Text { color: parent.ink; } }
        }
    }

    #[test]
    fn exported_slint_compiles() {
        let same =
            |app: &App, fixture: &str| assert_eq!(export(app, 0), fixture.replace("\r\n", "\n"));
        let mut app = App::new();
        same(&app, include_str!("../tests/fixtures/glass.slint"));
        app.update(Message::ToggleTheme);
        app.update(Message::Select(Material::Clay));
        app.update(Message::Set(Param::Opacity, 0.5));
        app.update(Message::Set(Param::BackdropBlur, 8.0));
        same(&app, include_str!("../tests/fixtures/embossed.slint"));
    }
}
