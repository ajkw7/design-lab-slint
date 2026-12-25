//! Sends what the user does in the window to [`App`], and shows the result.

use crate::model::{
    button_style, layer_alpha, scene_base, scene_shape, tinted_fill, App, Backdrop, ButtonStyle,
    Color, GlassStyle, Material, Message, HUES, MATERIALS, SLIDERS,
};
use crate::toolkit::{export, BACKDROPS, EXPORTS};
use crate::{
    platform, ButtonLook, Chrome, Look, MainWindow, PanelLook, SceneKind, SliderData, StyleData,
};
use slint::{ComponentHandle, Global, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

pub struct Controller {
    ui: slint::Weak<MainWindow>,
    app: RefCell<App>,
    /// Updated in place: a new model would replace a slider while it is
    /// being dragged.
    sliders: Rc<VecModel<SliderData>>,
    saved: Rc<VecModel<StyleData>>,
}

fn color(c: Color) -> slint::Color {
    slint::Color::from_argb_f32(c.a, c.r, c.g, c.b)
}

fn panel_look(style: GlassStyle) -> PanelLook {
    let embossed = style.emboss > 0.0;
    let mut fill = tinted_fill(style);
    if embossed {
        fill.a = layer_alpha(fill.a);
    }
    PanelLook {
        fill: color(fill),
        border: color(style.border),
        border_width: style.border_w,
        radius: style.radius,
        shadow: color(style.shadow),
        shadow_x: style.shadow_x,
        shadow_y: style.shadow_y,
        shadow_blur: style.shadow_blur,
        embossed,
        emboss: color(Color {
            a: style.emboss,
            ..Color::WHITE
        }),
        backdrop_blur: style.backdrop_blur,
    }
}

fn button_look(b: ButtonStyle) -> ButtonLook {
    ButtonLook {
        fill: color(b.fill),
        fill_hover: color(b.fill_hover),
        label: color(b.label),
        label_hover: color(b.label_hover),
        border: color(b.border),
        border_width: b.border_w,
        radius: b.radius,
        shadow: color(b.shadow),
        shadow_x: b.shadow_x,
        shadow_y: b.shadow_y,
        shadow_blur: b.shadow_blur,
    }
}

fn labels<'a>(labels: impl Iterator<Item = &'a str>) -> ModelRc<SharedString> {
    ModelRc::new(labels.map(SharedString::from).collect::<VecModel<_>>())
}

/// Nearest multiple of `step`: a dragged slider gives any value.
fn snap(value: f32, step: f32) -> f32 {
    // Dividing by a whole number keeps 0.01 steps exact.
    let per_unit = (1.0 / step).round();
    (value * per_unit).round() / per_unit
}

impl Controller {
    /// Switches to the backdrop of the operating system, if there is one.
    pub fn try_native_backdrop(&self) -> bool {
        let Some(ui) = self.ui.upgrade() else {
            return false;
        };
        let dark = self.app.borrow().dark;
        let applied = platform::apply_native_backdrop(ui.window(), dark);
        if applied {
            self.app.borrow_mut().native = true;
            self.send(Message::Backdrop(Backdrop::Native));
        }
        applied
    }

    fn send(&self, message: Message) {
        let Some(ui) = self.ui.upgrade() else { return };
        let theme = matches!(message, Message::ToggleTheme);
        self.app.borrow_mut().update(message);
        let app = self.app.borrow();
        if theme && app.native {
            platform::apply_native_backdrop(ui.window(), app.dark);
        }
        self.show(&ui, &app);
    }

    fn show(&self, ui: &MainWindow, app: &App) {
        let ink = app.ink();
        let thin = Material::Thin.style(app.dark);
        let look = Look::get(ui);
        look.set_dark(app.dark);
        look.set_ink(color(ink));
        look.set_button(button_look(button_style(thin, ink, false)));
        look.set_button_primary(button_look(button_style(thin, ink, true)));
        ui.set_controls(panel_look(Material::Thick.style(app.dark)));

        let index = MATERIALS.iter().position(|&(m, _)| m == app.selected);
        ui.set_selected_material(index.map_or(-1, |i| i as i32));
        ui.set_native_available(app.native);
        ui.set_scene(match app.backdrop {
            Backdrop::Cards => SceneKind::Cards,
            Backdrop::Orbs => SceneKind::Orbs,
            Backdrop::Stripes => SceneKind::Stripes,
            Backdrop::Solid => SceneKind::Solid,
            Backdrop::Native => SceneKind::Native,
        });
        let index = BACKDROPS.iter().position(|&(b, _)| b == app.backdrop);
        ui.set_selected_backdrop(index.map_or(-1, |i| i as i32));
        ui.set_scene_base(color(scene_base(app.backdrop, app.dark, app.solid())));
        let shapes = HUES.map(|hue| color(scene_shape(hue, app.dark)));
        ui.set_scene_shapes(ModelRc::new(VecModel::from_slice(&shapes)));

        let (text, _) = app.panel_text();
        ui.set_preview(panel_look(app.custom));
        ui.set_preview_ink(color(text));
        ui.set_preview_button(button_look(button_style(app.custom, text, false)));
        ui.set_preview_button_primary(button_look(button_style(app.custom, text, true)));
        ui.set_chrome(match app.selected {
            Material::MacOs | Material::MacSidebar => Chrome::Mac,
            Material::Win11 | Material::Acrylic => Chrome::Windows,
            _ => Chrome::None,
        });
        ui.set_contrast(app.contrast_note().into());
        ui.set_facts(app.facts().into());
        ui.set_copied(app.copied.map_or(-1, |i| i as i32));

        for (row, data) in slider_data(app).into_iter().enumerate() {
            if self.sliders.row_data(row).as_ref() != Some(&data) {
                self.sliders.set_row_data(row, data);
            }
        }
        let saved: Vec<StyleData> = app
            .library
            .styles
            .iter()
            .map(|style| StyleData {
                name: style.name.as_str().into(),
                shown: app.shows(style),
            })
            .collect();
        if !self.saved.iter().eq(saved.iter().cloned()) {
            self.saved.set_vec(saved);
        }
        ui.set_style_name(app.style_name.as_str().into());
        ui.set_can_save(!app.style_name.trim().is_empty());
        ui.set_name_taken(app.name_taken());
        ui.set_notice(app.library.notice.as_deref().unwrap_or_default().into());
    }
}

fn slider_data(app: &App) -> Vec<SliderData> {
    let mut style = app.custom;
    SLIDERS
        .iter()
        .map(|&(param, label, step)| SliderData {
            label: label.into(),
            value: *style.param(param),
            minimum: *param.range().start(),
            maximum: *param.range().end(),
            step,
        })
        .collect()
}

/// Connects the window to `app` and shows its first state.
pub fn wire_up(ui: &MainWindow, app: App) -> Rc<Controller> {
    let controller = Rc::new(Controller {
        ui: ui.as_weak(),
        sliders: Rc::new(VecModel::from(slider_data(&app))),
        saved: Rc::default(),
        app: RefCell::new(app),
    });
    ui.set_glass_labels(labels(MATERIALS[..10].iter().map(|m| m.1)));
    ui.set_other_labels(labels(MATERIALS[10..17].iter().map(|m| m.1)));
    ui.set_desktop_labels(labels(MATERIALS[17..].iter().map(|m| m.1)));
    ui.set_backdrop_labels(labels(BACKDROPS.iter().map(|b| b.1)));
    ui.set_export_labels(labels(EXPORTS.into_iter()));
    ui.set_sliders(controller.sliders.clone().into());
    ui.set_saved(controller.saved.clone().into());

    let c = controller.clone();
    ui.on_toggle_theme(move || c.send(Message::ToggleTheme));
    let c = controller.clone();
    ui.on_select_material(move |i| c.send(Message::Select(MATERIALS[i as usize].0)));
    let c = controller.clone();
    ui.on_select_backdrop(move |i| c.send(Message::Backdrop(BACKDROPS[i as usize].0)));
    let c = controller.clone();
    ui.on_slider_moved(move |i, value| {
        let (param, _, step) = SLIDERS[i as usize];
        c.send(Message::Set(param, snap(value, step)));
    });
    let c = controller.clone();
    ui.on_reset(move || c.send(Message::Reset));
    let c = controller.clone();
    ui.on_export_text(move |i| export(&c.app.borrow(), i as usize).into());
    let c = controller.clone();
    ui.on_exported(move |i| c.send(Message::Copied(i as usize)));
    let c = controller.clone();
    ui.on_style_name_edited(move |name| c.send(Message::StyleName(name.into())));
    let c = controller.clone();
    ui.on_save_style(move || c.send(Message::SaveStyle));
    let c = controller.clone();
    ui.on_load_style(move |i| c.send(Message::LoadStyle(i as usize)));
    let c = controller.clone();
    ui.on_delete_style(move |i| c.send(Message::DeleteStyle(i as usize)));

    controller.show(ui, &controller.app.borrow());
    controller
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Param;
    use crate::styles::Library;

    #[test]
    fn snapped_values_are_the_ones_presets_use() {
        assert_eq!(snap(0.3512, 0.01), 0.35);
        assert_eq!(snap(2.74, 0.5), 2.5);
        assert_eq!(snap(19.6, 1.0), 20.0);
    }

    #[test]
    fn the_window_drives_the_app_and_shows_it() {
        i_slint_backend_testing::init_no_event_loop();
        let dir = std::env::temp_dir().join(format!("design_lab_ui_{}", std::process::id()));
        let library = Library::open(Some(dir.join("styles.json")));
        let ui = MainWindow::new().unwrap();
        let controller = wire_up(
            &ui,
            App {
                library,
                ..App::new()
            },
        );
        let radius = SLIDERS.iter().position(|s| s.0 == Param::Radius).unwrap();
        let clay = MATERIALS
            .iter()
            .position(|m| m.0 == Material::Clay)
            .unwrap() as i32;

        ui.invoke_select_material(clay);
        assert_eq!(
            (ui.get_selected_material(), ui.get_scene()),
            (clay, SceneKind::Solid)
        );
        assert!(ui.get_preview().embossed);
        ui.invoke_slider_moved(radius as i32, 5.2);
        assert_eq!(ui.get_preview().radius, 5.0);
        assert_eq!(ui.get_sliders().row_data(radius).unwrap().value, 5.0);

        ui.invoke_style_name_edited("Mine".into());
        assert!(ui.get_can_save() && !ui.get_name_taken());
        ui.invoke_save_style();
        assert!(ui.get_name_taken() && ui.get_saved().row_data(0).unwrap().shown);
        ui.invoke_reset();
        assert!(!ui.get_saved().row_data(0).unwrap().shown);
        ui.invoke_load_style(0);
        assert_eq!(ui.get_preview().radius, 5.0);
        ui.invoke_delete_style(0);
        assert_eq!(ui.get_saved().row_count(), 0);

        assert!(ui.invoke_export_text(0).contains("border-radius: 5.0px;"));
        ui.invoke_exported(0);
        assert_eq!(ui.get_copied(), 0);
        ui.invoke_toggle_theme();
        assert!(!Look::get(&ui).get_dark() && ui.get_copied() == -1);
        assert_eq!(controller.app.borrow().custom.radius, 5.0);
        std::fs::remove_dir_all(&dir).ok();
    }
}
