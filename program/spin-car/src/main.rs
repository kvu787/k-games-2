#![windows_subsystem = "windows"]

mod background_image;
#[rustfmt::skip]
#[allow(clippy::excessive_precision)]
mod car_mesh;
mod direct_x_math;
mod error;
mod json;
mod matrix;
mod mesh;
mod orthographic;
mod renderer;
mod settings;
mod simple_paint;
mod uv_sphere;
mod window;

use std::fs::File;
use std::io::Write;

use windows_bindings_raw::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetLocalTime, MB_ICONERROR, MB_OK, MessageBoxW,
    SYSTEMTIME, SetProcessDpiAwarenessContext,
};
use windows_core::{HSTRING, PCWSTR, w};

use crate::error::{Error, Result};
use crate::renderer::Renderer;
use crate::window::Window;

fn main() {
    let mut log = open_log();
    let exit_code = run(&mut log).unwrap_or_else(|error| {
        write_line(&mut log, &format!("Error: {error}"));
        show_error(&error);
        1
    });
    std::process::exit(exit_code);
}

fn run(log: &mut Option<File>) -> Result<i32> {
    write_line(log, "Application started.");
    let settings = settings::load()?;
    write_line(log, "Settings loaded.");

    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let window = Window::create()?;
    let (width, height) = window.client_size()?;
    let mut renderer = Renderer::new(window.handle(), width, height, &settings)?;
    window.show();

    loop {
        // Checked before handling messages, so that input is handled right before a frame is drawn.
        let ready = renderer.is_ready()?;
        window.service_messages();
        if let Some(exit_code) = window.exit_code() {
            write_line(log, &format!("Application exited with code {exit_code}."));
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

// None if it can't be opened, because the program can run without its log.
fn open_log() -> Option<File> {
    let exe = std::env::current_exe().ok()?;
    let directory = exe.parent()?.join("MyLogOutput").join(local_timestamp());
    std::fs::create_dir_all(&directory).ok()?;
    File::options()
        .append(true)
        .create(true)
        .open(directory.join("Application.log"))
        .ok()
}

fn local_timestamp() -> String {
    let mut time = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut time) };
    format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}-{:03}",
        time.wYear,
        time.wMonth,
        time.wDay,
        time.wHour,
        time.wMinute,
        time.wSecond,
        time.wMilliseconds
    )
}

fn write_line(log: &mut Option<File>, line: &str) {
    if let Some(log) = log {
        let _ = writeln!(log, "{line}");
    }
}

fn show_error(error: &Error) {
    let message = HSTRING::from(error.to_string());
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            PCWSTR(message.as_ptr()),
            w!("spin-car"),
            (MB_OK | MB_ICONERROR) as u32,
        )
    };
}
