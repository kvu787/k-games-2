//! Opens an empty window, and exits when the user closes it.

// Use the GUI subsystem, so that running the executable doesn't open a console.
#![windows_subsystem = "windows"]

use std::ptr::null_mut;
use windows_bindings_raw as win_api;
use windows_core as win_core;

const CLASS_NAME: win_core::PCWSTR = win_core::w!("create-window");
const WINDOW_TITLE: win_core::PCWSTR = win_core::w!("Create window");

fn main() -> win_core::Result<()> {
    create_window()?;
    run_message_loop()
}

/// Creates a visible window. It belongs to this thread, which must run its message loop.
fn create_window() -> win_core::Result<win_api::HWND> {
    // SAFETY: The strings are null-terminated and static, `window_class` outlives the call that
    // borrows it, and `window_proc` has the signature that Windows expects.
    unsafe {
        // Null means the module of this executable.
        let instance = win_api::GetModuleHandleW(win_core::PCWSTR::null());
        if instance.is_null() {
            return Err(win_core::Error::from_thread());
        }

        let window_class = win_api::WNDCLASSEXW {
            cbSize: size_of::<win_api::WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: win_api::LoadCursorW(null_mut(), win_api::IDC_ARROW),
            // Windows accepts a system color in place of a brush handle. It needs the `+ 1` to tell
            // color 0 from a null handle.
            hbrBackground: (win_api::COLOR_WINDOW + 1) as usize as win_api::HBRUSH,
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if win_api::RegisterClassExW(&window_class) == 0 {
            return Err(win_core::Error::from_thread());
        }

        let window = win_api::CreateWindowExW(
            0,
            CLASS_NAME,
            WINDOW_TITLE,
            (win_api::WS_OVERLAPPEDWINDOW | win_api::WS_VISIBLE) as u32,
            win_api::CW_USEDEFAULT,
            win_api::CW_USEDEFAULT,
            win_api::CW_USEDEFAULT,
            win_api::CW_USEDEFAULT,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            return Err(win_core::Error::from_thread());
        }

        Ok(window)
    }
}

/// Handles messages for this thread's windows until something calls `PostQuitMessage`.
fn run_message_loop() -> win_core::Result<()> {
    let mut message = win_api::MSG::default();

    loop {
        // SAFETY: `message` is valid for writes.
        // A null window means to get the messages for every window of this thread.
        let result = unsafe { win_api::GetMessageW(&mut message, null_mut(), 0, 0) };

        // Despite returning a `BOOL`, this has three outcomes.
        match result.0 {
            -1 => return Err(win_core::Error::from_thread()),
            // Got `WM_QUIT`.
            0 => return Ok(()),
            // SAFETY: `GetMessageW` filled in `message`.
            _ => unsafe {
                // Turns key presses into text input messages.
                let _ = win_api::TranslateMessage(&message);
                // Calls `window_proc`.
                win_api::DispatchMessageW(&message);
            },
        }
    }
}

/// Windows calls this for each message sent to the window.
unsafe extern "system" fn window_proc(
    window: win_api::HWND,
    message: u32,
    wparam: win_api::WPARAM,
    lparam: win_api::LPARAM,
) -> win_api::LRESULT {
    match message as i32 {
        win_api::WM_DESTROY => {
            // SAFETY: This has no preconditions.
            unsafe { win_api::PostQuitMessage(0) };
            0
        }
        // SAFETY: These are the arguments that Windows passed in.
        _ => unsafe { win_api::DefWindowProcW(window, message, wparam, lparam) },
    }
}
