use windows_bindings_raw::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};

use crate::error::Result;
use crate::renderer::Renderer;
use crate::settings::Settings;
use crate::window::Window;

// Returns the exit code.
pub fn run(settings: &Settings) -> Result<i32> {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let window = Window::create()?;
    let (width, height) = window.client_size()?;
    let mut renderer = Renderer::new(window.handle(), width, height, settings)?;
    window.show();

    loop {
        // Checked before handling messages, so that input is handled right before a frame is drawn.
        let ready = renderer.is_ready()?;
        window.service_messages();
        if let Some(exit_code) = window.exit_code() {
            return Ok(exit_code);
        }
        if window.is_minimized() {
            window.wait_for_message();
            continue;
        }
        if ready && !window.handle().is_null() {
            renderer.render(window.car_is_stationary())?;
        } else {
            // Polls instead of sleeping, which reacts soonest, at the cost of a CPU core.
            std::hint::spin_loop();
        }
    }
}
