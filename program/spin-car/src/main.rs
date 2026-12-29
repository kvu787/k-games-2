#![windows_subsystem = "windows"]

mod application;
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
use std::path::PathBuf;

use windows_bindings_raw::{GetLocalTime, MB_ICONERROR, MB_OK, MessageBoxW, SYSTEMTIME};
use windows_core::{HSTRING, PCWSTR, w};

use crate::error::{Error, Result};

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
    let exit_code = application::run(&settings)?;
    write_line(log, &format!("Application exited with code {exit_code}."));
    Ok(exit_code)
}

// None if it can't be opened, because the program can run without its log.
fn open_log() -> Option<File> {
    let directory = log_directory()?;
    std::fs::create_dir_all(&directory).ok()?;
    File::options()
        .append(true)
        .create(true)
        .open(directory.join("Application.log"))
        .ok()
}

fn log_directory() -> Option<PathBuf> {
    match std::env::var_os("SPIN_CAR_LOG_DIRECTORY") {
        Some(directory) if !directory.is_empty() => Some(directory.into()),
        // Next to the exe, wherever it was copied to.
        _ => {
            let exe = std::env::current_exe().ok()?;
            Some(exe.parent()?.join("MyLogOutput").join(local_timestamp()))
        }
    }
}

fn local_timestamp() -> String {
    let mut time = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut time) };
    format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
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
