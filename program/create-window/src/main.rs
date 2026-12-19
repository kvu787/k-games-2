//! Opens an empty window, and exits when the user closes it.

// Use the CUI subsystem so that a console is attached to output log messages.
#![windows_subsystem = "console"]

use std::ptr::null_mut;
use windows_bindings_raw as win_api;
use windows_core as win_core;

const CLASS_NAME: win_core::PCWSTR = win_core::w!("create-window");
const WINDOW_TITLE: win_core::PCWSTR = win_core::w!("Create window");

fn main() {
    let instance: *mut win_api::HINSTANCE__ = unsafe { win_api::GetModuleHandleW(win_core::PCWSTR::null()) };
    if instance.is_null() {
        panic!("GetModuleHandleW: {}", win_core::Error::from_thread().to_string());
    }

    let window_class: win_api::WNDCLASSEXW = win_api::WNDCLASSEXW {
        cbSize: size_of::<win_api::WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: null_mut(),
        hCursor: unsafe { win_api::LoadCursorW(null_mut(), win_api::IDC_ARROW) },
        // Windows accepts a system color in place of a brush handle. It needs the `+ 1` to tell
        // color 0 from a null handle.
        hbrBackground: (win_api::COLOR_WINDOW + 1) as usize as win_api::HBRUSH,
        lpszMenuName: win_core::PCWSTR::null(),
        lpszClassName: CLASS_NAME,
        hIconSm: null_mut(),
    };
    if unsafe { win_api::RegisterClassExW(&window_class) } == 0 {
        panic!("RegisterClassExW: {}", win_core::Error::from_thread().to_string());
    }

    let window: *mut win_api::HWND__ = unsafe { win_api::CreateWindowExW(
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
    ) };
    if window.is_null() {
        panic!("CreateWindowExW: {}", win_core::Error::from_thread().to_string());
    }

    let mut message: win_api::MSG = win_api::MSG::default();
    loop {
        let result: windows_core::BOOL = unsafe { win_api::GetMessageW(&mut message, null_mut(), 0, 0) };

        if result.0 == -1 {
            panic!("GetMessageW: {}", win_core::Error::from_thread().to_string());
        }

        if result.0 == 0 {
            break;
        }

        unsafe { let _ = win_api::TranslateMessage(&message); }
        unsafe { win_api::DispatchMessageW(&message); }
    }
}

unsafe extern "system" fn window_proc(
    window: win_api::HWND,
    message: u32,
    wparam: win_api::WPARAM,
    lparam: win_api::LPARAM,
) -> win_api::LRESULT {
    match message as i32 {
        win_api::WM_DESTROY => {
            unsafe { win_api::PostQuitMessage(0) };
            0
        }
        // The window moved to a monitor that has a different scale, or the user changed the scale.
        // Windows suggests a rectangle that keeps the window's apparent size.
        win_api::WM_DPICHANGED => {
            let rect: &win_api::RECT = unsafe { &*(lparam as *const win_api::RECT) };
            let _ = unsafe { win_api::SetWindowPos(
                window,
                null_mut(),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                (win_api::SWP_NOZORDER | win_api::SWP_NOACTIVATE) as u32,
            ) };
            0
        }
        _ => unsafe { win_api::DefWindowProcW(window, message, wparam, lparam) },
    }
}
