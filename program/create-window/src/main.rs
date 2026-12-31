// Use the CUI subsystem so that a console is attached to output log messages.
#![windows_subsystem = "console"]

extern crate windows_bindings_raw as winapi;
extern crate windows_core as wincore;

use std::ptr::null_mut as NULL;

use k;

const APP_NAME: wincore::PCWSTR = wincore::w!("create-window");

/*
    How does entry work in Rust when you want a GUI Windows program?

    The traditional entry for a C/C++ Windows program does this:
    - Entry function: int WINAPI wWinMain(HINSTANCE hInstance, HINSTANCE, PWSTR pCmdLine, int nCmdShow)
    - Linker option: /ENTRY:wWinMainCRTStartup

    You can also do a "plain main" entry with this:
    - Entry function: int main()
    - Functions for getting each wWinMain argument:
        - hInstance: GetModuleHandleW
        - hPrevInstance: This is always nullptr in 32-bit and 64-bit Windows
        - pCmdLine: GetCommandLineW
        - nCmdShow: GetStartupInfoW
    - Linker option: /ENTRY:mainCRTStartup

    Translate the "plain main" entry into Rust with this:
    - `int main()` becomes `fn main() -> std::process::ExitCode`
    - Use the windows-bindgen bindings for GetModuleHandleW, GetCommandLineW, and GetStartupInfoW
    - By default, Rust on Windows uses /ENTRY:mainCRTStartup, so you don't have to configure that
*/
fn main() -> std::process::ExitCode {
    k::windows::create_window(APP_NAME, Some(window_proc));

    let mut message: winapi::MSG = winapi::MSG::default();
    loop {
        //
        // Even though GetMessageW returns BOOL, the proper way to interpret it is:
        // * -1 means error
        // *  0 means WM_QUIT and you should break the loop
        // * >0 means continue the loop and proceed to message processing
        //
        // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmessagew
        //
        let result: wincore::BOOL = unsafe { winapi::GetMessageW(&mut message, NULL(), 0, 0) };

        if result.0 == -1 {
            k::windows::panic("GetMessageW");
        }

        if result.0 == 0 {
            return std::process::ExitCode::SUCCESS;
        }

        unsafe { let _ = winapi::TranslateMessage(&message); }
        unsafe { winapi::DispatchMessageW(&message); }
    }
}

unsafe extern "system" fn window_proc(window: winapi::HWND, message: u32, wparam: winapi::WPARAM, lparam: winapi::LPARAM) -> winapi::LRESULT {
    match message as i32 {
        // TODO: Handle WM_DPICHANGED
        winapi::WM_DESTROY =>
            {
                unsafe { winapi::PostQuitMessage(0) };
                0
            }
        _ =>
            {
                unsafe { winapi::DefWindowProcW(window, message, wparam, lparam) }
            }
    }
}
