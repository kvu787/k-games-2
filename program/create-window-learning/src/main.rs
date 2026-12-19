//! A minimal example of creating a window with the Win32 API.
//!
//! Instead of using a crate like `windows` or `windows-sys`, this declares the few Win32 types,
//! constants, and functions it needs by hand. Each declaration mirrors its C definition in the
//! Windows SDK headers (mostly WinUser.h) and keeps its C name, so you can look it up on
//! learn.microsoft.com.
//!
//! Creating a window takes three steps:
//!
//! 1. Register a window class, which tells Windows which function handles the window's messages.
//! 2. Create a window of that class.
//! 3. Run a message loop, which takes messages (input, resizing, closing, ...) off this thread's
//!    queue and sends them to the window's message handler, until the window is closed.

// This attribute tells the compiler to use the GUI subsystem instead of CUI subsystem in the
// executable, which means running the exe won't spawn a console and won't block execution in cmd
// or PowerShell
//
// https://learn.microsoft.com/en-us/windows/win32/debug/pe-format
// https://learn.microsoft.com/en-us/windows/console/console-allocation-policy
#![windows_subsystem = "windows"]

// Keep the C names of Win32 items instead of renaming them to Rust conventions.
#![allow(non_camel_case_types, non_snake_case, clippy::upper_case_acronyms)]

mod winapi;

use winapi::constants::*;
use winapi::functions::*;
use winapi::types::*;

fn main() {
    // These must stay alive while Windows uses pointers to them.
    let class_name = to_wide("CreateWindowLearning");
    let window_title = to_wide("Create Window Learning");

    // Every call into Win32 is unsafe, because Rust can't check what happens on the other side.
    unsafe {
        // A handle to this executable. Window classes belong to the module that registers them.
        let instance = GetModuleHandleW(std::ptr::null());

        // Step 1: register a window class.
        let window_class = WNDCLASSEXW {
            // Windows checks this to tell which version of the struct it was given.
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: window_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            // Instead of a brush handle, Win32 also accepts a system color index plus 1 here.
            hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            // NULL makes Windows look for a small icon in hIcon. Since hIcon is NULL too, the
            // window gets the default application icon.
            hIconSm: std::ptr::null_mut(),
        };
        let atom = RegisterClassExW(&window_class);
        assert!(
            atom != 0,
            "RegisterClassExW failed: {}",
            std::io::Error::last_os_error()
        );

        // Step 2: create a window of that class.
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null_mut(),
        );
        assert!(
            !window.is_null(),
            "CreateWindowExW failed: {}",
            std::io::Error::last_os_error()
        );

        // Step 3: run the message loop. GetMessageW waits for the next message, and returns 0 once
        // it gets WM_QUIT (or -1 on error).
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            // Turns key presses into character messages (WM_CHAR), for text input.
            TranslateMessage(&message);
            // Calls the window procedure of the window the message is for.
            DispatchMessageW(&message);
        }
    }
}

/// The window procedure. Windows calls it for each message sent to a window of our class.
unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        // The window is closing. (When the user clicks the close button, DefWindowProcW handles the
        // resulting WM_CLOSE by destroying the window.) Post WM_QUIT so the message loop ends.
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        // Let Windows handle everything else: drawing the title bar, moving, resizing, ...
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Converts a string to the null-terminated UTF-16 that `W` functions expect.
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
