extern crate windows_bindings_raw as win_api;
extern crate windows_core as win_core;

use std::ptr::null_mut as NULL;

pub fn create_window(window_title: win_core::PCWSTR, window_procedure: win_api::WNDPROC) -> win_api::HWND {
    let instance: win_api::HMODULE = unsafe { win_api::GetModuleHandleW(win_core::PCWSTR::null()) };
    if instance.is_null() {
        panic("GetModuleHandleW");
    }

    let cursor: win_api::HCURSOR = unsafe { win_api::LoadCursorW(NULL(), win_api::IDC_ARROW) };
    if cursor.is_null() {
        panic("LoadCursorW");
    }

    let window_class: win_api::WNDCLASSEXW = win_api::WNDCLASSEXW {
        cbSize: size_of::<win_api::WNDCLASSEXW>() as u32,
        style: 0, // We intentionally use the option-less default style here
        lpfnWndProc: window_procedure,
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: NULL(),
        hCursor: cursor,
        hbrBackground: (win_api::COLOR_WINDOW + 1) as win_api::HBRUSH,
        lpszMenuName: win_core::PCWSTR::null(),
        lpszClassName: window_title,
        hIconSm: NULL(),
    };
    if unsafe { win_api::RegisterClassExW(&window_class) } == 0 {
        panic("RegisterClassExW");
    }

    let window: win_api::HWND = unsafe { win_api::CreateWindowExW(
        0, // We intentionally use the option-less default style here
        window_title,
        window_title,

        // WS_POPUP removes the title bar and borders, making the windows borderless
        // WS_VISIBLE makes the window visible immediately
        win_api::WS_POPUP | (win_api::WS_VISIBLE as u32),

        // This assumes 4k resolution and hardcodes launching on the primary display
        0,
        0,
        3840,
        2160,

        NULL(),
        NULL(),
        instance,
        NULL(),
    ) };
    if window.is_null() {
        panic("CreateWindowExW");
    }

    window
}

pub fn panic(function_name: &str) {
    panic!("Exiting because Windows function '{}' got this error: '{}'", function_name, win_core::Error::from_thread().to_string());
}
