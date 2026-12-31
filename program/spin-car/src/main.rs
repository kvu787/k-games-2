#![windows_subsystem = "windows"]

extern crate windows_bindings_raw as winapi;
extern crate windows_core as wincore;

mod error;
mod json;
mod math;
mod render;
mod settings;

use std::fs::File;
use std::io::Write;
use std::ptr::{null, null_mut};

use crate::error::Error;
use crate::render::renderer::Renderer;

fn main() {
    let mut log = open_log();
    write_line(&mut log, "Application started.");
    let settings = settings::load().unwrap_or_else(|error| fail(&mut log, null_mut(), error));
    write_line(&mut log, "Settings loaded.");

    // The only window: always borderless fullscreen on the primary display.
    let _ = unsafe {
        winapi::SetProcessDpiAwarenessContext(winapi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
    };
    let instance = unsafe { winapi::GetModuleHandleW(wincore::PCWSTR::null()) };
    let class = winapi::WNDCLASSEXW {
        cbSize: size_of::<winapi::WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(window_procedure),
        hInstance: instance,
        hCursor: unsafe { winapi::LoadCursorW(null_mut(), winapi::IDC_ARROW) },
        lpszClassName: wincore::w!("SpinCarWindow"),
        ..Default::default()
    };
    if unsafe { winapi::RegisterClassExW(&class) } == 0 {
        fail(
            &mut log,
            null_mut(),
            Error::last_os_error("RegisterClassExW"),
        );
    }

    // The primary display's top left corner is always (0, 0).
    let monitor = unsafe {
        winapi::MonitorFromPoint(
            winapi::POINT { x: 0, y: 0 },
            winapi::MONITOR_DEFAULTTOPRIMARY as u32,
        )
    };
    let mut monitor_info = winapi::MONITORINFO {
        cbSize: size_of::<winapi::MONITORINFO>() as u32,
        ..Default::default()
    };
    if !unsafe { winapi::GetMonitorInfoW(monitor, &mut monitor_info) }.as_bool() {
        fail(
            &mut log,
            null_mut(),
            Error::last_os_error("GetMonitorInfoW"),
        );
    }
    let display = monitor_info.rcMonitor;

    // Hidden until the renderer is ready.
    let window = unsafe {
        winapi::CreateWindowExW(
            0,
            class.lpszClassName,
            wincore::w!("spin-car"),
            winapi::WS_POPUP,
            display.left,
            display.top,
            display.right - display.left,
            display.bottom - display.top,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        )
    };
    if window.is_null() {
        fail(
            &mut log,
            null_mut(),
            Error::last_os_error("CreateWindowExW"),
        );
    }

    let mut client = winapi::RECT::default();
    if !unsafe { winapi::GetClientRect(window, &mut client) }.as_bool() {
        fail(&mut log, window, Error::last_os_error("GetClientRect"));
    }
    let width = (client.right - client.left) as u32;
    let height = (client.bottom - client.top) as u32;
    let mut renderer = Renderer::new(window, width, height, &settings)
        .unwrap_or_else(|error| fail(&mut log, window, error));
    unsafe {
        // In the way that whatever started the program asked for.
        let _ = winapi::ShowWindow(window, winapi::SW_SHOWDEFAULT);
        let _ = winapi::UpdateWindow(window);
    }

    let mut car_is_stationary = false;
    loop {
        // Checked before handling messages, so that input is handled right before a frame is drawn.
        let ready = renderer
            .is_ready()
            .unwrap_or_else(|error| fail(&mut log, window, error));

        let mut message = winapi::MSG::default();
        while unsafe {
            winapi::PeekMessageW(&mut message, null_mut(), 0, 0, winapi::PM_REMOVE as u32)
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
                    null(),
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
            null_mut(),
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
