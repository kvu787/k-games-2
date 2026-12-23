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
use std::path::{Path, PathBuf};

use windows_bindings_raw::{GetLocalTime, MB_ICONERROR, MB_OK, MessageBoxW, SYSTEMTIME};
use windows_core::{HSTRING, PCWSTR, w};

use crate::error::{Error, Result};

fn main() {
    let mut log = None;
    let exit_code = run(&mut log).unwrap_or_else(|error| {
        if let Some(log) = &mut log {
            write_line(log, &format!("Error: {error}"));
        }
        show_error(&error);
        1
    });
    std::process::exit(exit_code);
}

// Leaves the log open for the caller, to write the error to.
fn run(log: &mut Option<File>) -> Result<i32> {
    let log = log.insert(open_log()?);
    write_line(log, "Application started.");
    let settings = settings::load()?;
    write_line(log, "Settings loaded.");
    let exit_code = application::run(&settings)?;
    write_line(log, &format!("Application exited with code {exit_code}."));
    Ok(exit_code)
}

fn open_log() -> Result<File> {
    let directory = log_directory();
    std::fs::create_dir_all(&directory)
        .and_then(|()| {
            File::options()
                .append(true)
                .create(true)
                .open(directory.join("Application.log"))
        })
        .map_err(|error| {
            Error::new(format!(
                "Could not open Application.log in {}: {error}",
                directory.display()
            ))
        })
}

fn log_directory() -> PathBuf {
    match std::env::var_os("RUST_DEMO_PORTED_LOG_DIRECTORY") {
        Some(directory) if !directory.is_empty() => directory.into(),
        // Next to Run.cmd, which is two folders above this package.
        _ => Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .join("MyLogOutput")
            .join(local_timestamp()),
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

// The program can run without its log.
fn write_line(log: &mut File, line: &str) {
    let _ = writeln!(log, "{line}");
}

fn show_error(error: &Error) {
    let message = HSTRING::from(error.to_string());
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            PCWSTR(message.as_ptr()),
            w!("rust-demo-ported"),
            (MB_OK | MB_ICONERROR) as u32,
        )
    };
}
