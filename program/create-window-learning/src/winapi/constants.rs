/// A normal top-level window: title bar, border, and minimize, maximize, and close buttons.
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
/// Show the window as soon as it's created, instead of calling `ShowWindow` afterwards.
pub const WS_VISIBLE: u32 = 0x1000_0000;
/// Let Windows pick the window's position or size.
pub const CW_USEDEFAULT: i32 = i32::MIN; // 0x80000000

/// Sent to a window after it's removed from the screen, while it's being destroyed.
pub const WM_DESTROY: u32 = 0x0002;

/// The standard arrow cursor. This isn't a real pointer: `MAKEINTRESOURCE` packs a numeric
/// resource ID into the pointer's value.
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
/// The system color of a window's background.
pub const COLOR_WINDOW: usize = 5;
