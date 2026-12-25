//! Design-language visualiser in Slint. The state is in `model.rs`, the
//! window in `ui/`, and `app.rs` connects the two.

use slint::{Timer, TimerMode};
use std::rc::Rc;
use std::time::Duration;

slint::include_modules!();

mod app;
mod model;
mod platform;
mod styles;
mod toolkit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    let controller = app::wire_up(&ui, model::App::open());

    ui.show()?;

    // Window::window_handle() has no native handle until the event loop has
    // created the window, which can take a few iterations after show(). So
    // try for a while; where there is no native backdrop, nothing changes.
    let timer = Rc::new(Timer::default());
    let running = Rc::downgrade(&timer);
    let mut attempts = 40;
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        attempts -= 1;
        if controller.try_native_backdrop() || attempts == 0 {
            if let Some(timer) = running.upgrade() {
                timer.stop();
            }
        }
    });

    ui.run()?;
    Ok(())
}
