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

use std::fs::File;
use std::io::Write;
use std::ptr::{null, null_mut};

use windows_bindings_raw::*;
use windows_core::{HSTRING, PCWSTR, w};

use crate::error::Error;
use crate::renderer::Renderer;

fn main() {
    let mut log = open_log();
    write_line(&mut log, "Application started.");
    let settings = settings::load().unwrap_or_else(|error| fail(&mut log, null_mut(), error));
    write_line(&mut log, "Settings loaded.");

    // The only window: always borderless fullscreen on the primary display.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let instance = unsafe { GetModuleHandleW(PCWSTR::null()) };
    let class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: (CS_HREDRAW | CS_VREDRAW) as u32,
        lpfnWndProc: Some(window_procedure),
        hInstance: instance,
        hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
        lpszClassName: w!("SpinCarWindow"),
        ..Default::default()
    };
    if unsafe { RegisterClassExW(&class) } == 0 {
        fail(
            &mut log,
            null_mut(),
            Error::last_os_error("RegisterClassExW"),
        );
    }

    // The primary display's top left corner is always (0, 0).
    let monitor =
        unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY as u32) };
    let mut monitor_info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !unsafe { GetMonitorInfoW(monitor, &mut monitor_info) }.as_bool() {
        fail(
            &mut log,
            null_mut(),
            Error::last_os_error("GetMonitorInfoW"),
        );
    }
    let display = monitor_info.rcMonitor;

    // Hidden until the renderer is ready.
    let window = unsafe {
        CreateWindowExW(
            0,
            class.lpszClassName,
            w!("spin-car"),
            WS_POPUP,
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

    let mut client = RECT::default();
    if !unsafe { GetClientRect(window, &mut client) }.as_bool() {
        fail(&mut log, window, Error::last_os_error("GetClientRect"));
    }
    let width = (client.right - client.left) as u32;
    let height = (client.bottom - client.top) as u32;
    let mut renderer = Renderer::new(window, width, height, &settings)
        .unwrap_or_else(|error| fail(&mut log, window, error));
    unsafe {
        // In the way that whatever started the program asked for.
        let _ = ShowWindow(window, SW_SHOWDEFAULT);
        let _ = UpdateWindow(window);
    }

    let mut car_is_stationary = false;
    loop {
        // Checked before handling messages, so that input is handled right before a frame is drawn.
        let ready = renderer
            .is_ready()
            .unwrap_or_else(|error| fail(&mut log, window, error));

        let mut message = MSG::default();
        while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE as u32) }.as_bool() {
            let is_repeat = message.lParam & (1 << 30) != 0;
            if message.message == WM_KEYDOWN as u32 && !is_repeat {
                if message.wParam == VK_ESCAPE as usize {
                    let _ = unsafe { DestroyWindow(window) };
                } else if message.wParam == usize::from(b'S') {
                    car_is_stationary = !car_is_stationary;
                }
            }
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        // The program ends with its only window, so it doesn't need a quit message.
        if !unsafe { IsWindow(window) }.as_bool() {
            break;
        }
        if unsafe { IsIconic(window) }.as_bool() {
            // Sleeps until there's another message.
            unsafe {
                MsgWaitForMultipleObjectsEx(
                    0,
                    null(),
                    INFINITE,
                    QS_ALLINPUT as u32,
                    MWMO_INPUTAVAILABLE as u32,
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
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message as i32 {
        WM_ERASEBKGND => 1,
        // Ignores the suggested size, which wouldn't cover the display.
        WM_DPICHANGED => 0,
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

// Logs and shows the error, and exits. `window` is null if there isn't one yet.
fn fail(log: &mut Option<File>, window: HWND, error: Error) -> ! {
    write_line(log, &format!("Error: {error}"));
    let message = HSTRING::from(error.to_string());
    unsafe {
        // Otherwise, it would stay on the screen behind the message without reacting to anything.
        let _ = DestroyWindow(window);
        MessageBoxW(
            null_mut(),
            PCWSTR(message.as_ptr()),
            w!("spin-car"),
            (MB_OK | MB_ICONERROR) as u32,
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
