//! Opens an empty window, and exits when the user closes it. While the window has the input focus,
//! it writes keyboard and mouse input to the console.

// Use the CUI subsystem so that a console is attached to output log messages.
#![windows_subsystem = "console"]

use gameinput_bindings as input_api;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows_bindings_raw as win_api;
use windows_core as win_core;
use windows_core::Interface;

const APP_NAME: win_core::PCWSTR = win_core::w!("create-window");

fn main() {
    let instance: win_api::HMODULE = unsafe { win_api::GetModuleHandleW(win_core::PCWSTR::null()) };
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
        lpszClassName: APP_NAME,
        hIconSm: null_mut(),
    };
    if unsafe { win_api::RegisterClassExW(&window_class) } == 0 {
        panic!("RegisterClassExW: {}", win_core::Error::from_thread().to_string());
    }

    let window: win_api::HWND = unsafe { win_api::CreateWindowExW(
        0,
        APP_NAME,
        APP_NAME,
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

    let game_input: input_api::IGameInput = input_api::GameInputCreate()
        .unwrap_or_else(|error| panic!("GameInputCreate: {error}"));

    //
    // A reading is the state of one input device at one moment. GameInput makes a new one whenever
    // a device reports input, and then calls the callbacks below. It calls them one at a time, on
    // a thread of its own. It only makes keyboard and mouse readings while this process has the
    // input focus.
    //
    // https://learn.microsoft.com/en-us/gaming/gdk/docs/features/common/input/advanced/input-callbacks
    //
    let mut keyboard_callback_token: input_api::GameInputCallbackToken = 0;
    unsafe { game_input.RegisterReadingCallback(
        None,
        input_api::GameInputKindKeyboard,
        None,
        Some(keyboard_reading_callback),
        Some(&mut keyboard_callback_token),
    ) }.ok().unwrap_or_else(|error| panic!("RegisterReadingCallback: {error}"));

    let mut mouse_callback_token: input_api::GameInputCallbackToken = 0;
    unsafe { game_input.RegisterReadingCallback(
        None,
        input_api::GameInputKindMouse,
        // GameInput passes this pointer back to the callback, which needs `game_input` to look up
        // the previous reading.
        Some(game_input.as_raw()),
        Some(mouse_reading_callback),
        Some(&mut mouse_callback_token),
    ) }.ok().unwrap_or_else(|error| panic!("RegisterReadingCallback: {error}"));

    let mut message: win_api::MSG = win_api::MSG::default();
    loop {
        //
        // Even though GetMessageW returns BOOL, the proper way to interpret it is:
        // * -1 means error
        // *  0 means WM_QUIT and you should break the loop
        // * >0 means continue the loop and proceed to message processing
        //
        // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmessagew
        //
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

    // UnregisterCallback waits for a callback that is running. So after this, no callback uses
    // `game_input` anymore, and it is safe to release it.
    unsafe { game_input.UnregisterCallback(keyboard_callback_token) };
    unsafe { game_input.UnregisterCallback(mouse_callback_token) };
}

/// Writes which keys are down.
unsafe extern "system" fn keyboard_reading_callback(
    _callback_token: input_api::GameInputCallbackToken,
    _context: *mut c_void,
    reading: win_core::Ref<input_api::IGameInputReading>,
) {
    let reading: &input_api::IGameInputReading = reading.unwrap();

    // A reading has one entry per key that is down, in the order in which they went down.
    let key_count: u32 = unsafe { reading.GetKeyCount() };
    let mut keys: Vec<input_api::GameInputKeyState> = vec![Default::default(); key_count as usize];
    let key_count: u32 = unsafe { reading.GetKeyState(key_count, keys.as_mut_ptr()) };
    keys.truncate(key_count as usize);

    println!("keyboard state: {keys:?}");
}

/// Writes the buttons, position and wheel of the mouse, and how far the mouse moved.
unsafe extern "system" fn mouse_reading_callback(
    _callback_token: input_api::GameInputCallbackToken,
    context: *mut c_void,
    reading: win_core::Ref<input_api::IGameInputReading>,
) {
    // `main` passes its `IGameInput` as the context, and keeps it alive until it has unregistered
    // this callback.
    let game_input: &input_api::IGameInput = unsafe { input_api::IGameInput::from_raw_borrowed(&context) }.unwrap();
    let reading: &input_api::IGameInputReading = reading.unwrap();

    let mut state: input_api::GameInputMouseState = Default::default();
    if !unsafe { reading.GetMouseState(&mut state) } {
        return;
    }
    println!("mouse state: {state:?}");

    //
    // A mouse reports how far it moved, not where it is. GameInput adds up those distances into
    // `positionX` and `positionY`, separately for each mouse. So how far the mouse moved is the
    // difference with the previous reading of the same mouse.
    //
    // https://learn.microsoft.com/en-us/gaming/gdk/docs/features/common/input/advanced/input-keyboard-mouse
    //
    let mut device: Option<input_api::IGameInputDevice> = None;
    unsafe { reading.GetDevice(&mut device) };
    let previous_reading: win_core::Result<input_api::IGameInputReading> = unsafe { game_input.GetPreviousReading(
        reading,
        input_api::GameInputKindMouse,
        device.as_ref(),
    ) };
    // This fails when GameInput no longer has the previous reading.
    let Ok(previous_reading) = previous_reading else {
        return;
    };
    let mut previous_state: input_api::GameInputMouseState = Default::default();
    if !unsafe { previous_reading.GetMouseState(&mut previous_state) } {
        return;
    }

    let delta_x: i64 = state.positionX - previous_state.positionX;
    let delta_y: i64 = state.positionY - previous_state.positionY;
    if delta_x != 0 || delta_y != 0 {
        println!("mousemove: ({delta_x}, {delta_y})");
    }
}

unsafe extern "system" fn window_proc(window: win_api::HWND, message: u32, wparam: win_api::WPARAM, lparam: win_api::LPARAM) -> win_api::LRESULT {
    match message as i32 {
        // TODO: Handle WM_DPICHANGED
        win_api::WM_DESTROY =>
            {
                unsafe { win_api::PostQuitMessage(0) };
                0
            }
        _ =>
            {
                unsafe { win_api::DefWindowProcW(window, message, wparam, lparam) }
            }
    }
}
