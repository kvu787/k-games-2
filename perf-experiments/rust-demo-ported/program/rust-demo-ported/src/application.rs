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
        window.service_messages();
        if let Some(exit_code) = window.exit_code() {
            return Ok(exit_code);
        }
        if window.is_minimized() {
            window.wait_for_message();
            continue;
        }
        if let Some(frame) = renderer.prepare_frame(|| window.service_messages())? {
            renderer.render(frame, window.car_is_stationary())?;
        }
    }
}
