// Use the CUI subsystem so that a console is attached to output log messages.
#![windows_subsystem = "console"]

extern crate windows_bindings_raw as winapi;
extern crate windows_core as wincore;

mod error;
mod json;
mod math;
mod render;
mod settings;

use std::fs::File;
use std::io::Write;
use std::ptr::null_mut as NULL;

use crate::error::Error;
use crate::render::renderer::Renderer;

use k;

fn main() {
    let mut log = open_log();
    write_line(&mut log, "Application started.");
    let settings = settings::load().unwrap_or_else(|error| fail(&mut log, NULL(), error));
    write_line(&mut log, "Settings loaded.");

    // The only window: always borderless fullscreen on the primary display.
    let _ = unsafe {
        winapi::SetProcessDpiAwarenessContext(winapi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
    };

    let window: winapi::HWND = k::windows::create_window(wincore::w!("spin-car"), Some(window_procedure));

    // Assumes 4K resolution display
    let mut renderer = Renderer::new(window, 3840, 2160, &settings)
        .unwrap_or_else(|error| fail(&mut log, window, error));

    let mut car_is_stationary = false;
    loop {
        // Checked before handling messages, so that input is handled right before a frame is drawn.
        let ready = renderer
            .is_ready()
            .unwrap_or_else(|error| fail(&mut log, window, error));

        let mut message = winapi::MSG::default();
        while unsafe {
            winapi::PeekMessageW(&mut message, NULL(), 0, 0, winapi::PM_REMOVE as u32)
        }
        .as_bool()
        {
            let is_repeat = message.lParam & (1 << 30) != 0;
            if message.message == winapi::WM_KEYDOWN as u32 && !is_repeat {
                if message.wParam == winapi::VK_ESCAPE as usize {
                    let _ = unsafe { winapi::DestroyWindow(window) };
                } else if message.wParam == usize::from(b'S') {
                    car_is_stationary = !car_is_stationary;
                }
            }
            unsafe {
                let _ = winapi::TranslateMessage(&message);
                winapi::DispatchMessageW(&message);
            }
        }

        // The program ends with its only window, so it doesn't need a quit message.
        if !unsafe { winapi::IsWindow(window) }.as_bool() {
            break;
        }
        if unsafe { winapi::IsIconic(window) }.as_bool() {
            // Sleeps until there's another message.
            unsafe {
                winapi::MsgWaitForMultipleObjectsEx(
                    0,
                    NULL(),
                    winapi::INFINITE,
                    winapi::QS_ALLINPUT as u32,
                    winapi::MWMO_INPUTAVAILABLE as u32,
                )
            };
        } else if ready {
            renderer
                .render(car_is_stationary)
                .unwrap_or_else(|error| fail(&mut log, window, error));
        } else {
            // Polls instead of sleeping, which reacts soonest, at the cost of a CPU core.
            std::hint::spin_loop();
        }
    }

    drop(renderer);
    write_line(&mut log, "Application exited.");
}

unsafe extern "system" fn window_procedure(
    window: winapi::HWND,
    message: u32,
    wparam: winapi::WPARAM,
    lparam: winapi::LPARAM,
) -> winapi::LRESULT {
    match message as i32 {
        winapi::WM_ERASEBKGND => 1,
        // Ignores the suggested size, which wouldn't cover the display.
        winapi::WM_DPICHANGED => 0,
        _ => unsafe { winapi::DefWindowProcW(window, message, wparam, lparam) },
    }
}

// Logs and shows the error, and exits. `window` is null if there isn't one yet.
fn fail(log: &mut Option<File>, window: winapi::HWND, error: Error) -> ! {
    write_line(log, &format!("Error: {error}"));
    let message = wincore::HSTRING::from(error.to_string());
    unsafe {
        // Otherwise, it would stay on the screen behind the message without reacting to anything.
        let _ = winapi::DestroyWindow(window);
        winapi::MessageBoxW(
            NULL(),
            wincore::PCWSTR(message.as_ptr()),
            wincore::w!("spin-car"),
            (winapi::MB_OK | winapi::MB_ICONERROR) as u32,
        );
    }
    std::process::exit(1);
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
    let mut time = winapi::SYSTEMTIME::default();
    unsafe { winapi::GetLocalTime(&mut time) };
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
