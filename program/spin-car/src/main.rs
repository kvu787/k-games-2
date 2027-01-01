// Use the CUI subsystem so that a console is attached to output log messages.
#![windows_subsystem = "console"]

extern crate windows_bindings_raw as winapi;
extern crate windows_core as wincore;

mod error;
mod math;
mod render;
mod settings;

use std::ptr::null_mut as NULL;

use crate::render::renderer::Renderer;

fn main() {
    let settings: settings::Settings = {
        // Verbose C-style version:
        let result: serde_json::Result::<settings::Settings> = serde_json::from_str::<settings::Settings>(include_str!("../Assets/Settings.json"));
        if result.is_err() {
            panic!("Failed to parse settings.json: {}", result.err().unwrap());
        }
        let settings: settings::Settings = result.unwrap();
        let result: std::result::Result<(), String> = settings.validate();
        if result.is_err() {
            panic!("Failed to validate settings.json: {}", result.err().unwrap());
        }

        /*
        // Concise idiomatic Rust version, uses Debug format:
        let settings: settings::Settings = serde_json::from_str(include_str!("../Assets/Settings.json")).expect("Failed to parse settings.json");
        settings.validate().expect("Failed to validate settings.json");
        */

        /*
        // Concise idiomatic Rust version 2, uses Display format:
        let settings: settings::Settings = serde_json::from_str(include_str!("../Assets/Settings.json")).unwrap_or_else(|error| panic!("Failed to parse settings.json: {error}"));
        settings.validate().unwrap_or_else(|error| panic!("Failed to validate settings.json: {error}"));
        */

        settings
    };

    // The only window: always borderless fullscreen on the primary display.
    let window: winapi::HWND = k::windows::create_window(wincore::w!("spin-car"), Some(window_procedure));

    // Assumes 4K resolution display
    let mut renderer = Renderer::new(window, 3840, 2160, &settings)
        .unwrap_or_else(|error| panic!("{error}"));

    loop {
        // Checked before handling messages, so that input is handled right before a frame is drawn.
        let ready = renderer
            .is_ready()
            .unwrap_or_else(|error| panic!("{error}"));

        let mut message = winapi::MSG::default();
        while unsafe {
            winapi::PeekMessageW(&mut message, NULL(), 0, 0, winapi::PM_REMOVE as u32)
        }
        .as_bool()
        {
            let is_repeat = message.lParam & (1 << 30) != 0;
            if (message.message == (winapi::WM_KEYDOWN as u32)) && (!is_repeat) && (message.wParam == (winapi::VK_ESCAPE as usize)) {
                let _ = unsafe { winapi::DestroyWindow(window) };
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
                .render()
                .unwrap_or_else(|error| panic!("{error}"));
        } else {
            // Polls instead of sleeping, which reacts soonest, at the cost of a CPU core.
            std::hint::spin_loop();
        }
    }

    drop(renderer);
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
