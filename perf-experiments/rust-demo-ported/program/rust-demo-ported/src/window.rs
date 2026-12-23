// The app's only window: always borderless fullscreen on the primary display.

use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::rc::Rc;

use windows_bindings_raw::*;
use windows_core::{HSTRING, PCWSTR, w};

use crate::error::{Error, Result};

const CLASS_NAME: PCWSTR = w!("RustDemoPortedWindow");

pub struct Window {
    // Windows keeps a pointer to it for `window_procedure`. It can't be a `Box`, because Rust doesn't
    // allow using a pointer to what's in a `Box` after the `Box` is moved.
    state: Rc<State>,
}

// `window_procedure` changes this while the rest of the program has it borrowed, so it's all `Cell`s.
struct State {
    // Null once the window is destroyed.
    window: Cell<HWND>,
    minimized: Cell<bool>,
    car_is_stationary: Cell<bool>,
    exit_code: Cell<Option<i32>>,
}

impl Window {
    // Hidden until `show`.
    pub fn create() -> Result<Self> {
        let state = Rc::new(State {
            window: Cell::new(null_mut()),
            minimized: Cell::new(false),
            car_is_stationary: Cell::new(false),
            exit_code: Cell::new(None),
        });
        unsafe {
            let instance = GetModuleHandleW(PCWSTR::null());
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: (CS_HREDRAW | CS_VREDRAW) as u32,
                lpfnWndProc: Some(window_procedure),
                hInstance: instance,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: CLASS_NAME,
                ..Default::default()
            };
            if RegisterClassExW(&class) == 0 {
                return Err(Error::last_os_error("RegisterClassExW"));
            }

            let monitor = primary_monitor()?;
            let window = CreateWindowExW(
                0,
                CLASS_NAME,
                w!("rust-demo-ported"),
                WS_POPUP,
                monitor.left,
                monitor.top,
                monitor.right - monitor.left,
                monitor.bottom - monitor.top,
                null_mut(),
                null_mut(),
                instance,
                Rc::as_ptr(&state).cast_mut().cast(),
            );
            if window.is_null() {
                return Err(Error::last_os_error("CreateWindowExW"));
            }
            state.window.set(window);
        }
        state.update_title();
        Ok(Self { state })
    }

    pub fn handle(&self) -> HWND {
        self.state.window.get()
    }

    pub fn client_size(&self) -> Result<(u32, u32)> {
        let mut client = RECT::default();
        if !unsafe { GetClientRect(self.handle(), &mut client) }.as_bool() {
            return Err(Error::last_os_error("GetClientRect"));
        }
        Ok((
            (client.right - client.left) as u32,
            (client.bottom - client.top) as u32,
        ))
    }

    pub fn show(&self) {
        unsafe {
            // In the way that whatever started the program asked for.
            let _ = ShowWindow(self.handle(), SW_SHOWDEFAULT);
            let _ = UpdateWindow(self.handle());
        }
    }

    // Handles everything that Windows has sent, and says whether to go on drawing.
    pub fn service_messages(&self) -> bool {
        let state = &self.state;
        let mut message = MSG::default();
        while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE as u32) }.as_bool() {
            if message.message == WM_QUIT as u32 {
                state.exit_code.set(Some(message.wParam as i32));
                break;
            }
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        state.exit_code.get().is_none() && !self.handle().is_null() && !self.is_minimized()
    }

    pub fn wait_for_message(&self) {
        unsafe {
            MsgWaitForMultipleObjectsEx(
                0,
                null(),
                INFINITE,
                QS_ALLINPUT as u32,
                MWMO_INPUTAVAILABLE as u32,
            )
        };
    }

    // Once the program should exit.
    pub fn exit_code(&self) -> Option<i32> {
        self.state.exit_code.get()
    }

    pub fn is_minimized(&self) -> bool {
        self.state.minimized.get()
    }

    pub fn car_is_stationary(&self) -> bool {
        self.state.car_is_stationary.get()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // It still exists if the program failed. It's detached from `state` first, because handling
        // WM_DESTROY would post a quit message, which would close the error message right away.
        if !self.handle().is_null() {
            unsafe { SetWindowLongPtrW(self.handle(), GWLP_USERDATA, 0) };
            let _ = unsafe { DestroyWindow(self.handle()) };
        }
    }
}

impl State {
    fn handle_message(
        &self,
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message as i32 {
            WM_CLOSE => {
                let _ = unsafe { DestroyWindow(window) };
                0
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                0
            }
            WM_NCDESTROY => {
                self.window.set(null_mut());
                unsafe {
                    SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                    DefWindowProcW(window, message, wparam, lparam)
                }
            }
            WM_ERASEBKGND => 1,
            WM_SIZE => {
                self.minimized.set(wparam == SIZE_MINIMIZED as usize);
                0
            }
            // Ignores the suggested size, which wouldn't cover the display.
            WM_DPICHANGED => 0,
            WM_KEYDOWN => {
                let is_repeat = lparam & (1 << 30) != 0;
                match wparam {
                    _ if is_repeat => 0,
                    key if key == VK_ESCAPE as usize => {
                        let _ = unsafe { DestroyWindow(window) };
                        0
                    }
                    key if key == usize::from(b'S') => {
                        self.car_is_stationary.set(!self.car_is_stationary.get());
                        self.update_title();
                        0
                    }
                    _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
                }
            }
            _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
        }
    }

    fn update_title(&self) {
        let car = if self.car_is_stationary.get() {
            "Stationary"
        } else {
            "Animated"
        };
        let title = HSTRING::from(format!(
            "rust-demo-ported | Car: {car} | S: stationary car  Esc: quit"
        ));
        let _ = unsafe { SetWindowTextW(self.window.get(), PCWSTR(title.as_ptr())) };
    }
}

unsafe extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if message == WM_NCCREATE as u32 {
            let creation = lparam as *const CREATESTRUCTW;
            SetWindowLongPtrW(window, GWLP_USERDATA, (*creation).lpCreateParams as isize);
        }
        // Null before WM_NCCREATE and after WM_NCDESTROY.
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *const State;
        match state.as_ref() {
            Some(state) => state.handle_message(window, message, wparam, lparam),
            None => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}

fn primary_monitor() -> Result<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        // The primary display's top left corner is always (0, 0).
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY as u32);
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return Err(Error::last_os_error("GetMonitorInfoW"));
        }
    }
    Ok(info.rcMonitor)
}
