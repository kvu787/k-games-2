//
// This attribute tells the compiler to use the GUI subsystem instead of CUI subsystem in the
// executable, which means running the exe won't spawn a console and won't block execution in cmd
// or PowerShell
//
// - Windows Portable Executable format: https://learn.microsoft.com/en-us/windows/win32/debug/pe-format
// - CUI vs GUI explanation: https://learn.microsoft.com/en-us/windows/console/console-allocation-policy
//
#![windows_subsystem = "windows"]

#![allow(non_camel_case_types, non_snake_case, clippy::upper_case_acronyms)]

mod winapi;

use winapi::constants::*;
use winapi::functions::*;
use winapi::types::*;

//
// This aims to replicate the functionality of wWinMain.
//
// https://learn.microsoft.com/en-us/windows/win32/learnwin32/your-first-windows-program
// https://learn.microsoft.com/en-us/windows/win32/learnwin32/windows-hello-world-sample
// https://github.com/microsoft/Windows-classic-samples/tree/main/Samples/Win7Samples/begin/LearnWin32/HelloWorld
//
fn main() {
    let app_name = to_wide(env!("CARGO_PKG_NAME"));

    // TODO: Retrieve pCmdLine and nCmdShow

    // Every call into Win32 is unsafe because Rust can't check what happens on the other side.
    unsafe {
        let instance: HMODULE = GetModuleHandleW(std::ptr::null());

        let window_class: WNDCLASSEXW = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: window_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
            lpszMenuName: std::ptr::null(),
            lpszClassName: app_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        let atom = RegisterClassExW(&window_class);
        assert!(atom != 0, "RegisterClassExW failed: {}", std::io::Error::last_os_error());

        let window: HWND = CreateWindowExW(
            0,
            app_name.as_ptr(),
            app_name.as_ptr(),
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
