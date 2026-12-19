//! Opens an empty window, and exits when the user closes it.

// Use the GUI subsystem, so that running the executable doesn't open a console.
#![windows_subsystem = "windows"]

use std::ptr::null_mut;
use windows_bindings_raw as winapi;
use windows_core::{Error, PCWSTR, Result, w};

const CLASS_NAME: PCWSTR = w!("create-window");
const WINDOW_TITLE: PCWSTR = w!("Create window");

fn main() -> Result<()> {
    create_window()?;
    run_message_loop()
}

/// Creates a visible window. It belongs to this thread, which must run its message loop.
fn create_window() -> Result<winapi::HWND> {
    // SAFETY: The strings are null-terminated and static, `window_class` outlives the call that
    // borrows it, and `window_proc` has the signature that Windows expects.
    unsafe {
        // Null means the module of this executable.
        let instance = winapi::GetModuleHandleW(PCWSTR::null());
        if instance.is_null() {
            return Err(Error::from_thread());
        }

        let window_class = winapi::WNDCLASSEXW {
            cbSize: size_of::<winapi::WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: winapi::LoadCursorW(null_mut(), winapi::IDC_ARROW),
            // Windows accepts a system color in place of a brush handle. It needs the `+ 1` to tell
            // color 0 from a null handle.
            hbrBackground: (winapi::COLOR_WINDOW + 1) as usize as winapi::HBRUSH,
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if winapi::RegisterClassExW(&window_class) == 0 {
            return Err(Error::from_thread());
        }

        let window = winapi::CreateWindowExW(
            0,
            CLASS_NAME,
            WINDOW_TITLE,
            (winapi::WS_OVERLAPPEDWINDOW | winapi::WS_VISIBLE) as u32,
            winapi::CW_USEDEFAULT,
            winapi::CW_USEDEFAULT,
            winapi::CW_USEDEFAULT,
            winapi::CW_USEDEFAULT,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            return Err(Error::from_thread());
        }

        Ok(window)
    }
}

/// Handles messages for this thread's windows until something calls `PostQuitMessage`.
fn run_message_loop() -> Result<()> {
    let mut message = winapi::MSG::default();

    loop {
        // SAFETY: `message` is valid for writes.
        // A null window means to get the messages for every window of this thread.
        let result = unsafe { winapi::GetMessageW(&mut message, null_mut(), 0, 0) };

        // Despite returning a `BOOL`, this has three outcomes.
        match result.0 {
            -1 => return Err(Error::from_thread()),
            // Got `WM_QUIT`.
            0 => return Ok(()),
            // SAFETY: `GetMessageW` filled in `message`.
            _ => unsafe {
                // Turns key presses into text input messages.
                let _ = winapi::TranslateMessage(&message);
                // Calls `window_proc`.
                winapi::DispatchMessageW(&message);
            },
        }
    }
}

/// Windows calls this for each message sent to the window.
unsafe extern "system" fn window_proc(
    window: winapi::HWND,
    message: u32,
    wparam: winapi::WPARAM,
    lparam: winapi::LPARAM,
) -> winapi::LRESULT {
    match message as i32 {
        winapi::WM_DESTROY => {
            // SAFETY: This has no preconditions.
            unsafe { winapi::PostQuitMessage(0) };
            0
        }
        // SAFETY: These are the arguments that Windows passed in.
        _ => unsafe { winapi::DefWindowProcW(window, message, wparam, lparam) },
    }
}
