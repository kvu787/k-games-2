// Use the CUI subsystem so that a console is attached to output log messages.
#![windows_subsystem = "console"]

extern crate windows_bindings_raw as winapi;
extern crate windows_core as wincore;

mod error;
mod json;
mod math;
mod render;
mod settings;

use std::ptr::null_mut as NULL;

use crate::error::Error;
use crate::render::renderer::Renderer;

use k;

fn main() {
    let settings = settings::load().unwrap_or_else(|error: Error| panic!("{error}"));

    // The only window: always borderless fullscreen on the primary display.
    let _ = unsafe {
        winapi::SetProcessDpiAwarenessContext(winapi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
    };

    let window: winapi::HWND = k::windows::create_window(wincore::w!("spin-car"), Some(window_procedure));

    // Assumes 4K resolution display
    let mut renderer = Renderer::new(window, 3840, 2160, &settings)
        .unwrap_or_else(|error| panic!("{error}"));

    let mut car_is_stationary = false;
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
                    NULL(),
                    winapi::INFINITE,
                    winapi::QS_ALLINPUT as u32,
                    winapi::MWMO_INPUTAVAILABLE as u32,
                )
            };
        } else if ready {
            renderer
                .render(car_is_stationary)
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
