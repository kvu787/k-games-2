windows_core::link!("user32.dll" "system" fn AdjustWindowRect(lprect : LPRECT, dwstyle : DWORD, bmenu : windows_core::BOOL) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : HANDLE) -> windows_core::BOOL);
windows_core::link!("ole32.dll" "system" fn CoCreateInstance(rclsid : *const IID, punkouter : *mut core::ffi::c_void, dwclscontext : DWORD, riid : *const IID, ppv : *mut LPVOID) -> windows_core::HRESULT);
windows_core::link!("ole32.dll" "system" fn CoInitializeEx(pvreserved : LPVOID, dwcoinit : DWORD) -> windows_core::HRESULT);
windows_core::link!("ole32.dll" "system" fn CoUninitialize());
windows_core::link!("dxgi.dll" "system" fn CreateDXGIFactory2(flags : UINT, riid : *const IID, ppfactory : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("kernel32.dll" "system" fn CreateEventW(lpeventattributes : LPSECURITY_ATTRIBUTES, bmanualreset : windows_core::BOOL, binitialstate : windows_core::BOOL, lpname : windows_core::PCWSTR) -> HANDLE);
windows_core::link!("user32.dll" "system" fn CreateWindowExW(dwexstyle : DWORD, lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR, dwstyle : DWORD, x : i32, y : i32, nwidth : i32, nheight : i32, hwndparent : HWND, hmenu : HMENU, hinstance : HINSTANCE, lpparam : LPVOID) -> HWND);
windows_core::link!("d3d12.dll" "system" fn D3D12CreateDevice(padapter : *mut core::ffi::c_void, minimumfeaturelevel : D3D_FEATURE_LEVEL, riid : *const IID, ppdevice : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("d3d12.dll" "system" fn D3D12GetDebugInterface(riid : *const IID, ppvdebug : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("d3d12.dll" "system" fn D3D12SerializeRootSignature(prootsignature : *const D3D12_ROOT_SIGNATURE_DESC, version : D3D_ROOT_SIGNATURE_VERSION, ppblob : *mut *mut core::ffi::c_void, pperrorblob : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("d3dcompiler_47.dll" "system" fn D3DCompile(psrcdata : LPCVOID, srcdatasize : SIZE_T, psourcename : windows_core::PCSTR, pdefines : *const D3D_SHADER_MACRO, pinclude : *mut core::ffi::c_void, pentrypoint : windows_core::PCSTR, ptarget : windows_core::PCSTR, flags1 : UINT, flags2 : UINT, ppcode : *mut *mut core::ffi::c_void, pperrormsgs : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("user32.dll" "system" fn DefWindowProcW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> LRESULT);
windows_core::link!("user32.dll" "system" fn DestroyWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DispatchMessageW(lpmsg : *const MSG) -> LRESULT);
windows_core::link!("user32.dll" "system" fn GetClientRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn GetLocalTime(lpsystemtime : LPSYSTEMTIME));
windows_core::link!("user32.dll" "system" fn GetMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn GetModuleHandleW(lpmodulename : windows_core::PCWSTR) -> HMODULE);
windows_core::link!("user32.dll" "system" fn GetMonitorInfoW(hmonitor : HMONITOR, lpmi : LPMONITORINFO) -> windows_core::BOOL);
#[cfg(target_arch = "x86")]
windows_core::link!("user32.dll" "system" "GetWindowLongW" fn GetWindowLongPtrW(hwnd : HWND, nindex : i32) -> LONG);
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
windows_core::link!("user32.dll" "system" fn GetWindowLongPtrW(hwnd : HWND, nindex : i32) -> LONG_PTR);
windows_core::link!("user32.dll" "system" fn IsIconic(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn IsWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn LoadCursorW(hinstance : HINSTANCE, lpcursorname : windows_core::PCWSTR) -> HCURSOR);
windows_core::link!("user32.dll" "system" fn MessageBoxW(hwnd : HWND, lptext : windows_core::PCWSTR, lpcaption : windows_core::PCWSTR, utype : UINT) -> i32);
windows_core::link!("user32.dll" "system" fn MonitorFromPoint(pt : POINT, dwflags : DWORD) -> HMONITOR);
windows_core::link!("user32.dll" "system" fn MsgWaitForMultipleObjectsEx(ncount : DWORD, phandles : *const HANDLE, dwmilliseconds : DWORD, dwwakemask : DWORD, dwflags : DWORD) -> DWORD);
windows_core::link!("user32.dll" "system" fn PeekMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT, wremovemsg : UINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn PostQuitMessage(nexitcode : i32));
windows_core::link!("user32.dll" "system" fn RegisterClassExW(param0 : *const WNDCLASSEXW) -> ATOM);
windows_core::link!("user32.dll" "system" fn SetProcessDpiAwarenessContext(value : DPI_AWARENESS_CONTEXT) -> windows_core::BOOL);
#[cfg(target_arch = "x86")]
windows_core::link!("user32.dll" "system" "SetWindowLongW" fn SetWindowLongPtrW(hwnd : HWND, nindex : i32, dwnewlong : LONG) -> LONG);
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
windows_core::link!("user32.dll" "system" fn SetWindowLongPtrW(hwnd : HWND, nindex : i32, dwnewlong : LONG_PTR) -> LONG_PTR);
windows_core::link!("user32.dll" "system" fn SetWindowPos(hwnd : HWND, hwndinsertafter : HWND, x : i32, y : i32, cx : i32, cy : i32, uflags : UINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SetWindowTextW(hwnd : HWND, lpstring : windows_core::PCWSTR) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn ShowWindow(hwnd : HWND, ncmdshow : i32) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn TranslateMessage(lpmsg : *const MSG) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn UpdateWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn WaitForSingleObject(hhandle : HANDLE, dwmilliseconds : DWORD) -> DWORD);
pub type ATOM = u16;
pub type BYTE = u8;
pub type CLSCTX = i32;
pub const CLSCTX_INPROC_SERVER: CLSCTX = 1;
pub const CLSID_WICImagingFactory: windows_core::GUID =
    windows_core::GUID::from_u128(0xcacaf262_9370_4615_a13b_9f5539da4c0a);
pub type COINIT = i32;
pub const COINIT_MULTITHREADED: COINIT = 0;
pub const COLOR_WINDOW: i32 = 5;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CREATESTRUCTW {
    pub lpCreateParams: LPVOID,
    pub hInstance: HINSTANCE,
    pub hMenu: HMENU,
    pub hwndParent: HWND,
    pub cy: i32,
    pub cx: i32,
    pub y: i32,
    pub x: i32,
    pub style: LONG,
    pub lpszName: windows_core::PCWSTR,
    pub lpszClass: windows_core::PCWSTR,
    pub dwExStyle: DWORD,
}
impl Default for CREATESTRUCTW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub const CS_HREDRAW: i32 = 2;
pub const CS_VREDRAW: i32 = 1;
pub const CW_USEDEFAULT: i32 = -2147483648;
pub const D3D10_PRIMITIVE_TOPOLOGY_LINELIST: D3D_PRIMITIVE_TOPOLOGY = 2;
pub const D3D10_PRIMITIVE_TOPOLOGY_LINELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = 10;
pub const D3D10_PRIMITIVE_TOPOLOGY_LINESTRIP: D3D_PRIMITIVE_TOPOLOGY = 3;
pub const D3D10_PRIMITIVE_TOPOLOGY_LINESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = 11;
pub const D3D10_PRIMITIVE_TOPOLOGY_POINTLIST: D3D_PRIMITIVE_TOPOLOGY = 1;
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLELIST: D3D_PRIMITIVE_TOPOLOGY = 4;
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = 12;
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP: D3D_PRIMITIVE_TOPOLOGY = 5;
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = 13;
pub const D3D10_PRIMITIVE_TOPOLOGY_UNDEFINED: D3D_PRIMITIVE_TOPOLOGY = 0;
pub const D3D11_PRIMITIVE_TOPOLOGY_10_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 42;
pub const D3D11_PRIMITIVE_TOPOLOGY_11_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 43;
pub const D3D11_PRIMITIVE_TOPOLOGY_12_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 44;
pub const D3D11_PRIMITIVE_TOPOLOGY_13_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 45;
pub const D3D11_PRIMITIVE_TOPOLOGY_14_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 46;
pub const D3D11_PRIMITIVE_TOPOLOGY_15_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 47;
pub const D3D11_PRIMITIVE_TOPOLOGY_16_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 48;
pub const D3D11_PRIMITIVE_TOPOLOGY_17_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 49;
pub const D3D11_PRIMITIVE_TOPOLOGY_18_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 50;
pub const D3D11_PRIMITIVE_TOPOLOGY_19_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 51;
pub const D3D11_PRIMITIVE_TOPOLOGY_1_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 33;
pub const D3D11_PRIMITIVE_TOPOLOGY_20_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 52;
pub const D3D11_PRIMITIVE_TOPOLOGY_21_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 53;
pub const D3D11_PRIMITIVE_TOPOLOGY_22_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 54;
pub const D3D11_PRIMITIVE_TOPOLOGY_23_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 55;
pub const D3D11_PRIMITIVE_TOPOLOGY_24_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 56;
pub const D3D11_PRIMITIVE_TOPOLOGY_25_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 57;
pub const D3D11_PRIMITIVE_TOPOLOGY_26_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 58;
pub const D3D11_PRIMITIVE_TOPOLOGY_27_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 59;
pub const D3D11_PRIMITIVE_TOPOLOGY_28_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 60;
pub const D3D11_PRIMITIVE_TOPOLOGY_29_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 61;
pub const D3D11_PRIMITIVE_TOPOLOGY_2_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 34;
pub const D3D11_PRIMITIVE_TOPOLOGY_30_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 62;
pub const D3D11_PRIMITIVE_TOPOLOGY_31_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 63;
pub const D3D11_PRIMITIVE_TOPOLOGY_32_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 64;
pub const D3D11_PRIMITIVE_TOPOLOGY_3_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 35;
pub const D3D11_PRIMITIVE_TOPOLOGY_4_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 36;
pub const D3D11_PRIMITIVE_TOPOLOGY_5_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 37;
pub const D3D11_PRIMITIVE_TOPOLOGY_6_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 38;
pub const D3D11_PRIMITIVE_TOPOLOGY_7_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 39;
pub const D3D11_PRIMITIVE_TOPOLOGY_8_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 40;
pub const D3D11_PRIMITIVE_TOPOLOGY_9_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 41;
pub const D3D11_PRIMITIVE_TOPOLOGY_LINELIST: D3D_PRIMITIVE_TOPOLOGY = 2;
pub const D3D11_PRIMITIVE_TOPOLOGY_LINELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = 10;
pub const D3D11_PRIMITIVE_TOPOLOGY_LINESTRIP: D3D_PRIMITIVE_TOPOLOGY = 3;
pub const D3D11_PRIMITIVE_TOPOLOGY_LINESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = 11;
pub const D3D11_PRIMITIVE_TOPOLOGY_POINTLIST: D3D_PRIMITIVE_TOPOLOGY = 1;
pub const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST: D3D_PRIMITIVE_TOPOLOGY = 4;
pub const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = 12;
pub const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP: D3D_PRIMITIVE_TOPOLOGY = 5;
pub const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = 13;
pub const D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED: D3D_PRIMITIVE_TOPOLOGY = 0;
pub type D3D12_BLEND = i32;
pub const D3D12_BLEND_ALPHA_FACTOR: D3D12_BLEND = 20;
pub const D3D12_BLEND_BLEND_FACTOR: D3D12_BLEND = 14;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_BLEND_DESC {
    pub AlphaToCoverageEnable: windows_core::BOOL,
    pub IndependentBlendEnable: windows_core::BOOL,
    pub RenderTarget: [D3D12_RENDER_TARGET_BLEND_DESC; 8],
}
impl Default for D3D12_BLEND_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub const D3D12_BLEND_DEST_ALPHA: D3D12_BLEND = 7;
pub const D3D12_BLEND_DEST_COLOR: D3D12_BLEND = 9;
pub const D3D12_BLEND_INV_ALPHA_FACTOR: D3D12_BLEND = 21;
pub const D3D12_BLEND_INV_BLEND_FACTOR: D3D12_BLEND = 15;
pub const D3D12_BLEND_INV_DEST_ALPHA: D3D12_BLEND = 8;
pub const D3D12_BLEND_INV_DEST_COLOR: D3D12_BLEND = 10;
pub const D3D12_BLEND_INV_SRC1_ALPHA: D3D12_BLEND = 19;
pub const D3D12_BLEND_INV_SRC1_COLOR: D3D12_BLEND = 17;
pub const D3D12_BLEND_INV_SRC_ALPHA: D3D12_BLEND = 6;
pub const D3D12_BLEND_INV_SRC_COLOR: D3D12_BLEND = 4;
pub const D3D12_BLEND_ONE: D3D12_BLEND = 2;
pub type D3D12_BLEND_OP = i32;
pub const D3D12_BLEND_OP_ADD: D3D12_BLEND_OP = 1;
pub const D3D12_BLEND_OP_MAX: D3D12_BLEND_OP = 5;
pub const D3D12_BLEND_OP_MIN: D3D12_BLEND_OP = 4;
pub const D3D12_BLEND_OP_REV_SUBTRACT: D3D12_BLEND_OP = 3;
pub const D3D12_BLEND_OP_SUBTRACT: D3D12_BLEND_OP = 2;
pub const D3D12_BLEND_SRC1_ALPHA: D3D12_BLEND = 18;
pub const D3D12_BLEND_SRC1_COLOR: D3D12_BLEND = 16;
pub const D3D12_BLEND_SRC_ALPHA: D3D12_BLEND = 5;
pub const D3D12_BLEND_SRC_ALPHA_SAT: D3D12_BLEND = 11;
pub const D3D12_BLEND_SRC_COLOR: D3D12_BLEND = 3;
pub const D3D12_BLEND_ZERO: D3D12_BLEND = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_BOX {
    pub left: UINT,
    pub top: UINT,
    pub front: UINT,
    pub right: UINT,
    pub bottom: UINT,
    pub back: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_BUFFER_RTV {
    pub FirstElement: UINT64,
    pub NumElements: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_BUFFER_SRV {
    pub FirstElement: UINT64,
    pub NumElements: UINT,
    pub StructureByteStride: UINT,
    pub Flags: D3D12_BUFFER_SRV_FLAGS,
}
pub type D3D12_BUFFER_SRV_FLAGS = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_BUFFER_UAV {
    pub FirstElement: UINT64,
    pub NumElements: UINT,
    pub StructureByteStride: UINT,
    pub CounterOffsetInBytes: UINT64,
    pub Flags: D3D12_BUFFER_UAV_FLAGS,
}
pub type D3D12_BUFFER_UAV_FLAGS = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_CACHED_PIPELINE_STATE {
    pub pCachedBlob: *const core::ffi::c_void,
    pub CachedBlobSizeInBytes: SIZE_T,
}
impl Default for D3D12_CACHED_PIPELINE_STATE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_CLEAR_FLAGS = i32;
pub const D3D12_CLEAR_FLAG_DEPTH: D3D12_CLEAR_FLAGS = 1;
pub const D3D12_CLEAR_FLAG_STENCIL: D3D12_CLEAR_FLAGS = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_CLEAR_VALUE {
    pub Format: DXGI_FORMAT,
    pub Anonymous: D3D12_CLEAR_VALUE_0,
}
impl Default for D3D12_CLEAR_VALUE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_CLEAR_VALUE_0 {
    pub Color: [FLOAT; 4],
    pub DepthStencil: D3D12_DEPTH_STENCIL_VALUE,
}
impl Default for D3D12_CLEAR_VALUE_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_COLOR_WRITE_ENABLE = i32;
pub const D3D12_COLOR_WRITE_ENABLE_ALL: D3D12_COLOR_WRITE_ENABLE = 15;
pub const D3D12_COLOR_WRITE_ENABLE_ALPHA: D3D12_COLOR_WRITE_ENABLE = 8;
pub const D3D12_COLOR_WRITE_ENABLE_BLUE: D3D12_COLOR_WRITE_ENABLE = 4;
pub const D3D12_COLOR_WRITE_ENABLE_GREEN: D3D12_COLOR_WRITE_ENABLE = 2;
pub const D3D12_COLOR_WRITE_ENABLE_RED: D3D12_COLOR_WRITE_ENABLE = 1;
pub type D3D12_COMMAND_LIST_TYPE = i32;
pub const D3D12_COMMAND_LIST_TYPE_BUNDLE: D3D12_COMMAND_LIST_TYPE = 1;
pub const D3D12_COMMAND_LIST_TYPE_COMPUTE: D3D12_COMMAND_LIST_TYPE = 2;
pub const D3D12_COMMAND_LIST_TYPE_COPY: D3D12_COMMAND_LIST_TYPE = 3;
pub const D3D12_COMMAND_LIST_TYPE_DIRECT: D3D12_COMMAND_LIST_TYPE = 0;
pub const D3D12_COMMAND_LIST_TYPE_NONE: D3D12_COMMAND_LIST_TYPE = -1;
pub const D3D12_COMMAND_LIST_TYPE_VIDEO_DECODE: D3D12_COMMAND_LIST_TYPE = 4;
pub const D3D12_COMMAND_LIST_TYPE_VIDEO_ENCODE: D3D12_COMMAND_LIST_TYPE = 6;
pub const D3D12_COMMAND_LIST_TYPE_VIDEO_PROCESS: D3D12_COMMAND_LIST_TYPE = 5;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_COMMAND_QUEUE_DESC {
    pub Type: D3D12_COMMAND_LIST_TYPE,
    pub Priority: INT,
    pub Flags: D3D12_COMMAND_QUEUE_FLAGS,
    pub NodeMask: UINT,
}
pub type D3D12_COMMAND_QUEUE_FLAGS = i32;
pub const D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT: D3D12_COMMAND_QUEUE_FLAGS = 1;
pub const D3D12_COMMAND_QUEUE_FLAG_NONE: D3D12_COMMAND_QUEUE_FLAGS = 0;
pub type D3D12_COMMAND_QUEUE_PRIORITY = i32;
pub const D3D12_COMMAND_QUEUE_PRIORITY_GLOBAL_REALTIME: D3D12_COMMAND_QUEUE_PRIORITY = 10000;
pub const D3D12_COMMAND_QUEUE_PRIORITY_HIGH: D3D12_COMMAND_QUEUE_PRIORITY = 100;
pub const D3D12_COMMAND_QUEUE_PRIORITY_NORMAL: D3D12_COMMAND_QUEUE_PRIORITY = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_COMMAND_SIGNATURE_DESC {
    pub ByteStride: UINT,
    pub NumArgumentDescs: UINT,
    pub pArgumentDescs: *const D3D12_INDIRECT_ARGUMENT_DESC,
    pub NodeMask: UINT,
}
impl Default for D3D12_COMMAND_SIGNATURE_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_COMPARISON_FUNC = i32;
pub const D3D12_COMPARISON_FUNC_ALWAYS: D3D12_COMPARISON_FUNC = 8;
pub const D3D12_COMPARISON_FUNC_EQUAL: D3D12_COMPARISON_FUNC = 3;
pub const D3D12_COMPARISON_FUNC_GREATER: D3D12_COMPARISON_FUNC = 5;
pub const D3D12_COMPARISON_FUNC_GREATER_EQUAL: D3D12_COMPARISON_FUNC = 7;
pub const D3D12_COMPARISON_FUNC_LESS: D3D12_COMPARISON_FUNC = 2;
pub const D3D12_COMPARISON_FUNC_LESS_EQUAL: D3D12_COMPARISON_FUNC = 4;
pub const D3D12_COMPARISON_FUNC_NEVER: D3D12_COMPARISON_FUNC = 1;
pub const D3D12_COMPARISON_FUNC_NONE: D3D12_COMPARISON_FUNC = 0;
pub const D3D12_COMPARISON_FUNC_NOT_EQUAL: D3D12_COMPARISON_FUNC = 6;
#[repr(C)]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct D3D12_COMPUTE_PIPELINE_STATE_DESC {
    pub pRootSignature: core::mem::ManuallyDrop<Option<ID3D12RootSignature>>,
    pub CS: D3D12_SHADER_BYTECODE,
    pub NodeMask: UINT,
    pub CachedPSO: D3D12_CACHED_PIPELINE_STATE,
    pub Flags: D3D12_PIPELINE_STATE_FLAGS,
}
pub type D3D12_CONSERVATIVE_RASTERIZATION_MODE = i32;
pub const D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF: D3D12_CONSERVATIVE_RASTERIZATION_MODE = 0;
pub const D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON: D3D12_CONSERVATIVE_RASTERIZATION_MODE = 1;
pub const D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT: i32 = 256;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_CONSTANT_BUFFER_VIEW_DESC {
    pub BufferLocation: D3D12_GPU_VIRTUAL_ADDRESS,
    pub SizeInBytes: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_CPU_DESCRIPTOR_HANDLE {
    pub ptr: SIZE_T,
}
pub type D3D12_CPU_PAGE_PROPERTY = i32;
pub const D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE: D3D12_CPU_PAGE_PROPERTY = 1;
pub const D3D12_CPU_PAGE_PROPERTY_UNKNOWN: D3D12_CPU_PAGE_PROPERTY = 0;
pub const D3D12_CPU_PAGE_PROPERTY_WRITE_BACK: D3D12_CPU_PAGE_PROPERTY = 3;
pub const D3D12_CPU_PAGE_PROPERTY_WRITE_COMBINE: D3D12_CPU_PAGE_PROPERTY = 2;
pub type D3D12_CULL_MODE = i32;
pub const D3D12_CULL_MODE_BACK: D3D12_CULL_MODE = 3;
pub const D3D12_CULL_MODE_FRONT: D3D12_CULL_MODE = 2;
pub const D3D12_CULL_MODE_NONE: D3D12_CULL_MODE = 1;
pub const D3D12_DEFAULT_SAMPLE_MASK: u32 = 4294967295;
pub const D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING: i32 = 5768;
pub const D3D12_DEFAULT_STENCIL_READ_MASK: i32 = 255;
pub const D3D12_DEFAULT_STENCIL_WRITE_MASK: i32 = 255;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_DEPTH_STENCILOP_DESC {
    pub StencilFailOp: D3D12_STENCIL_OP,
    pub StencilDepthFailOp: D3D12_STENCIL_OP,
    pub StencilPassOp: D3D12_STENCIL_OP,
    pub StencilFunc: D3D12_COMPARISON_FUNC,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_DEPTH_STENCIL_DESC {
    pub DepthEnable: windows_core::BOOL,
    pub DepthWriteMask: D3D12_DEPTH_WRITE_MASK,
    pub DepthFunc: D3D12_COMPARISON_FUNC,
    pub StencilEnable: windows_core::BOOL,
    pub StencilReadMask: UINT8,
    pub StencilWriteMask: UINT8,
    pub FrontFace: D3D12_DEPTH_STENCILOP_DESC,
    pub BackFace: D3D12_DEPTH_STENCILOP_DESC,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_DEPTH_STENCIL_VALUE {
    pub Depth: FLOAT,
    pub Stencil: UINT8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_DEPTH_STENCIL_VIEW_DESC {
    pub Format: DXGI_FORMAT,
    pub ViewDimension: D3D12_DSV_DIMENSION,
    pub Flags: D3D12_DSV_FLAGS,
    pub Anonymous: D3D12_DEPTH_STENCIL_VIEW_DESC_0,
}
impl Default for D3D12_DEPTH_STENCIL_VIEW_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_DEPTH_STENCIL_VIEW_DESC_0 {
    pub Texture1D: D3D12_TEX1D_DSV,
    pub Texture1DArray: D3D12_TEX1D_ARRAY_DSV,
    pub Texture2D: D3D12_TEX2D_DSV,
    pub Texture2DArray: D3D12_TEX2D_ARRAY_DSV,
    pub Texture2DMS: D3D12_TEX2DMS_DSV,
    pub Texture2DMSArray: D3D12_TEX2DMS_ARRAY_DSV,
}
impl Default for D3D12_DEPTH_STENCIL_VIEW_DESC_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_DEPTH_WRITE_MASK = i32;
pub const D3D12_DEPTH_WRITE_MASK_ALL: D3D12_DEPTH_WRITE_MASK = 1;
pub const D3D12_DEPTH_WRITE_MASK_ZERO: D3D12_DEPTH_WRITE_MASK = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_DESCRIPTOR_HEAP_DESC {
    pub Type: D3D12_DESCRIPTOR_HEAP_TYPE,
    pub NumDescriptors: UINT,
    pub Flags: D3D12_DESCRIPTOR_HEAP_FLAGS,
    pub NodeMask: UINT,
}
pub type D3D12_DESCRIPTOR_HEAP_FLAGS = i32;
pub const D3D12_DESCRIPTOR_HEAP_FLAG_NONE: D3D12_DESCRIPTOR_HEAP_FLAGS = 0;
pub const D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE: D3D12_DESCRIPTOR_HEAP_FLAGS = 1;
pub type D3D12_DESCRIPTOR_HEAP_TYPE = i32;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV: D3D12_DESCRIPTOR_HEAP_TYPE = 0;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_DSV: D3D12_DESCRIPTOR_HEAP_TYPE = 3;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_NUM_TYPES: D3D12_DESCRIPTOR_HEAP_TYPE = 4;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_RTV: D3D12_DESCRIPTOR_HEAP_TYPE = 2;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER: D3D12_DESCRIPTOR_HEAP_TYPE = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_DESCRIPTOR_RANGE {
    pub RangeType: D3D12_DESCRIPTOR_RANGE_TYPE,
    pub NumDescriptors: UINT,
    pub BaseShaderRegister: UINT,
    pub RegisterSpace: UINT,
    pub OffsetInDescriptorsFromTableStart: UINT,
}
pub const D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND: u32 = 4294967295;
pub type D3D12_DESCRIPTOR_RANGE_TYPE = i32;
pub const D3D12_DESCRIPTOR_RANGE_TYPE_CBV: D3D12_DESCRIPTOR_RANGE_TYPE = 2;
pub const D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER: D3D12_DESCRIPTOR_RANGE_TYPE = 3;
pub const D3D12_DESCRIPTOR_RANGE_TYPE_SRV: D3D12_DESCRIPTOR_RANGE_TYPE = 0;
pub const D3D12_DESCRIPTOR_RANGE_TYPE_UAV: D3D12_DESCRIPTOR_RANGE_TYPE = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_DISCARD_REGION {
    pub NumRects: UINT,
    pub pRects: *const D3D12_RECT,
    pub FirstSubresource: UINT,
    pub NumSubresources: UINT,
}
impl Default for D3D12_DISCARD_REGION {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_DSV_DIMENSION = i32;
pub const D3D12_DSV_DIMENSION_TEXTURE1D: D3D12_DSV_DIMENSION = 1;
pub const D3D12_DSV_DIMENSION_TEXTURE1DARRAY: D3D12_DSV_DIMENSION = 2;
pub const D3D12_DSV_DIMENSION_TEXTURE2D: D3D12_DSV_DIMENSION = 3;
pub const D3D12_DSV_DIMENSION_TEXTURE2DARRAY: D3D12_DSV_DIMENSION = 4;
pub const D3D12_DSV_DIMENSION_TEXTURE2DMS: D3D12_DSV_DIMENSION = 5;
pub const D3D12_DSV_DIMENSION_TEXTURE2DMSARRAY: D3D12_DSV_DIMENSION = 6;
pub const D3D12_DSV_DIMENSION_UNKNOWN: D3D12_DSV_DIMENSION = 0;
pub type D3D12_DSV_FLAGS = i32;
pub const D3D12_DSV_FLAG_NONE: D3D12_DSV_FLAGS = 0;
pub const D3D12_DSV_FLAG_READ_ONLY_DEPTH: D3D12_DSV_FLAGS = 1;
pub const D3D12_DSV_FLAG_READ_ONLY_STENCIL: D3D12_DSV_FLAGS = 2;
pub type D3D12_FEATURE = i32;
pub const D3D12_FEATURE_APPLICATION_SPECIFIC_DRIVER_STATE: D3D12_FEATURE = 56;
pub const D3D12_FEATURE_ARCHITECTURE: D3D12_FEATURE = 1;
pub const D3D12_FEATURE_ARCHITECTURE1: D3D12_FEATURE = 16;
pub const D3D12_FEATURE_BYTECODE_BYPASS_HASH_SUPPORTED: D3D12_FEATURE = 57;
pub const D3D12_FEATURE_COMMAND_QUEUE_PRIORITY: D3D12_FEATURE = 20;
pub const D3D12_FEATURE_CROSS_NODE: D3D12_FEATURE = 25;
pub const D3D12_FEATURE_D3D12_OPTIONS: D3D12_FEATURE = 0;
pub const D3D12_FEATURE_D3D12_OPTIONS1: D3D12_FEATURE = 8;
pub const D3D12_FEATURE_D3D12_OPTIONS10: D3D12_FEATURE = 39;
pub const D3D12_FEATURE_D3D12_OPTIONS11: D3D12_FEATURE = 40;
pub const D3D12_FEATURE_D3D12_OPTIONS12: D3D12_FEATURE = 41;
pub const D3D12_FEATURE_D3D12_OPTIONS13: D3D12_FEATURE = 42;
pub const D3D12_FEATURE_D3D12_OPTIONS14: D3D12_FEATURE = 43;
pub const D3D12_FEATURE_D3D12_OPTIONS15: D3D12_FEATURE = 44;
pub const D3D12_FEATURE_D3D12_OPTIONS16: D3D12_FEATURE = 45;
pub const D3D12_FEATURE_D3D12_OPTIONS17: D3D12_FEATURE = 46;
pub const D3D12_FEATURE_D3D12_OPTIONS18: D3D12_FEATURE = 47;
pub const D3D12_FEATURE_D3D12_OPTIONS19: D3D12_FEATURE = 48;
pub const D3D12_FEATURE_D3D12_OPTIONS2: D3D12_FEATURE = 18;
pub const D3D12_FEATURE_D3D12_OPTIONS20: D3D12_FEATURE = 49;
pub const D3D12_FEATURE_D3D12_OPTIONS21: D3D12_FEATURE = 53;
pub const D3D12_FEATURE_D3D12_OPTIONS3: D3D12_FEATURE = 21;
pub const D3D12_FEATURE_D3D12_OPTIONS4: D3D12_FEATURE = 23;
pub const D3D12_FEATURE_D3D12_OPTIONS5: D3D12_FEATURE = 27;
pub const D3D12_FEATURE_D3D12_OPTIONS6: D3D12_FEATURE = 30;
pub const D3D12_FEATURE_D3D12_OPTIONS7: D3D12_FEATURE = 32;
pub const D3D12_FEATURE_D3D12_OPTIONS8: D3D12_FEATURE = 36;
pub const D3D12_FEATURE_D3D12_OPTIONS9: D3D12_FEATURE = 37;
pub const D3D12_FEATURE_D3D12_TIGHT_ALIGNMENT: D3D12_FEATURE = 54;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_FEATURE_DATA_SHADER_MODEL {
    pub HighestShaderModel: D3D_SHADER_MODEL,
}
pub const D3D12_FEATURE_DISPLAYABLE: D3D12_FEATURE = 28;
pub const D3D12_FEATURE_EXISTING_HEAPS: D3D12_FEATURE = 22;
pub const D3D12_FEATURE_FEATURE_LEVELS: D3D12_FEATURE = 2;
pub const D3D12_FEATURE_FORMAT_INFO: D3D12_FEATURE = 5;
pub const D3D12_FEATURE_FORMAT_SUPPORT: D3D12_FEATURE = 3;
pub const D3D12_FEATURE_GPU_VIRTUAL_ADDRESS_SUPPORT: D3D12_FEATURE = 6;
pub const D3D12_FEATURE_HARDWARE_COPY: D3D12_FEATURE = 52;
pub const D3D12_FEATURE_MULTISAMPLE_QUALITY_LEVELS: D3D12_FEATURE = 4;
pub const D3D12_FEATURE_PLACED_RESOURCE_SUPPORT_INFO: D3D12_FEATURE = 51;
pub const D3D12_FEATURE_PREDICATION: D3D12_FEATURE = 50;
pub const D3D12_FEATURE_PROTECTED_RESOURCE_SESSION_SUPPORT: D3D12_FEATURE = 10;
pub const D3D12_FEATURE_PROTECTED_RESOURCE_SESSION_TYPES: D3D12_FEATURE = 34;
pub const D3D12_FEATURE_PROTECTED_RESOURCE_SESSION_TYPE_COUNT: D3D12_FEATURE = 33;
pub const D3D12_FEATURE_QUERY_META_COMMAND: D3D12_FEATURE = 31;
pub const D3D12_FEATURE_ROOT_SIGNATURE: D3D12_FEATURE = 12;
pub const D3D12_FEATURE_SERIALIZATION: D3D12_FEATURE = 24;
pub const D3D12_FEATURE_SHADER_CACHE: D3D12_FEATURE = 19;
pub const D3D12_FEATURE_SHADER_CACHE_ABI_SUPPORT: D3D12_FEATURE = 61;
pub const D3D12_FEATURE_SHADER_MODEL: D3D12_FEATURE = 7;
pub type D3D12_FENCE_FLAGS = i32;
pub const D3D12_FENCE_FLAG_NONE: D3D12_FENCE_FLAGS = 0;
pub const D3D12_FENCE_FLAG_NON_MONITORED: D3D12_FENCE_FLAGS = 4;
pub const D3D12_FENCE_FLAG_SHARED: D3D12_FENCE_FLAGS = 1;
pub const D3D12_FENCE_FLAG_SHARED_CROSS_ADAPTER: D3D12_FENCE_FLAGS = 2;
pub type D3D12_FILL_MODE = i32;
pub const D3D12_FILL_MODE_SOLID: D3D12_FILL_MODE = 3;
pub const D3D12_FILL_MODE_WIREFRAME: D3D12_FILL_MODE = 2;
pub type D3D12_FILTER = i32;
pub const D3D12_FILTER_ANISOTROPIC: D3D12_FILTER = 85;
pub const D3D12_FILTER_COMPARISON_ANISOTROPIC: D3D12_FILTER = 213;
pub const D3D12_FILTER_COMPARISON_MIN_LINEAR_MAG_MIP_POINT: D3D12_FILTER = 144;
pub const D3D12_FILTER_COMPARISON_MIN_LINEAR_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 145;
pub const D3D12_FILTER_COMPARISON_MIN_MAG_ANISOTROPIC_MIP_POINT: D3D12_FILTER = 212;
pub const D3D12_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 148;
pub const D3D12_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR: D3D12_FILTER = 149;
pub const D3D12_FILTER_COMPARISON_MIN_MAG_MIP_POINT: D3D12_FILTER = 128;
pub const D3D12_FILTER_COMPARISON_MIN_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 129;
pub const D3D12_FILTER_COMPARISON_MIN_POINT_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 132;
pub const D3D12_FILTER_COMPARISON_MIN_POINT_MAG_MIP_LINEAR: D3D12_FILTER = 133;
pub const D3D12_FILTER_MAXIMUM_ANISOTROPIC: D3D12_FILTER = 469;
pub const D3D12_FILTER_MAXIMUM_MIN_LINEAR_MAG_MIP_POINT: D3D12_FILTER = 400;
pub const D3D12_FILTER_MAXIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 401;
pub const D3D12_FILTER_MAXIMUM_MIN_MAG_ANISOTROPIC_MIP_POINT: D3D12_FILTER = 468;
pub const D3D12_FILTER_MAXIMUM_MIN_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 404;
pub const D3D12_FILTER_MAXIMUM_MIN_MAG_MIP_LINEAR: D3D12_FILTER = 405;
pub const D3D12_FILTER_MAXIMUM_MIN_MAG_MIP_POINT: D3D12_FILTER = 384;
pub const D3D12_FILTER_MAXIMUM_MIN_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 385;
pub const D3D12_FILTER_MAXIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 388;
pub const D3D12_FILTER_MAXIMUM_MIN_POINT_MAG_MIP_LINEAR: D3D12_FILTER = 389;
pub const D3D12_FILTER_MINIMUM_ANISOTROPIC: D3D12_FILTER = 341;
pub const D3D12_FILTER_MINIMUM_MIN_LINEAR_MAG_MIP_POINT: D3D12_FILTER = 272;
pub const D3D12_FILTER_MINIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 273;
pub const D3D12_FILTER_MINIMUM_MIN_MAG_ANISOTROPIC_MIP_POINT: D3D12_FILTER = 340;
pub const D3D12_FILTER_MINIMUM_MIN_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 276;
pub const D3D12_FILTER_MINIMUM_MIN_MAG_MIP_LINEAR: D3D12_FILTER = 277;
pub const D3D12_FILTER_MINIMUM_MIN_MAG_MIP_POINT: D3D12_FILTER = 256;
pub const D3D12_FILTER_MINIMUM_MIN_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 257;
pub const D3D12_FILTER_MINIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 260;
pub const D3D12_FILTER_MINIMUM_MIN_POINT_MAG_MIP_LINEAR: D3D12_FILTER = 261;
pub const D3D12_FILTER_MIN_LINEAR_MAG_MIP_POINT: D3D12_FILTER = 16;
pub const D3D12_FILTER_MIN_LINEAR_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 17;
pub const D3D12_FILTER_MIN_MAG_ANISOTROPIC_MIP_POINT: D3D12_FILTER = 84;
pub const D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 20;
pub const D3D12_FILTER_MIN_MAG_MIP_LINEAR: D3D12_FILTER = 21;
pub const D3D12_FILTER_MIN_MAG_MIP_POINT: D3D12_FILTER = 0;
pub const D3D12_FILTER_MIN_MAG_POINT_MIP_LINEAR: D3D12_FILTER = 1;
pub const D3D12_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT: D3D12_FILTER = 4;
pub const D3D12_FILTER_MIN_POINT_MAG_MIP_LINEAR: D3D12_FILTER = 5;
pub const D3D12_FLOAT32_MAX: f32 = 340282350000000000000000000000000000000.0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_GPU_DESCRIPTOR_HANDLE {
    pub ptr: UINT64,
}
pub type D3D12_GPU_VIRTUAL_ADDRESS = u64;
#[repr(C)]
#[derive(Clone, Debug, PartialEq)]
pub struct D3D12_GRAPHICS_PIPELINE_STATE_DESC {
    pub pRootSignature: core::mem::ManuallyDrop<Option<ID3D12RootSignature>>,
    pub VS: D3D12_SHADER_BYTECODE,
    pub PS: D3D12_SHADER_BYTECODE,
    pub DS: D3D12_SHADER_BYTECODE,
    pub HS: D3D12_SHADER_BYTECODE,
    pub GS: D3D12_SHADER_BYTECODE,
    pub StreamOutput: D3D12_STREAM_OUTPUT_DESC,
    pub BlendState: D3D12_BLEND_DESC,
    pub SampleMask: UINT,
    pub RasterizerState: D3D12_RASTERIZER_DESC,
    pub DepthStencilState: D3D12_DEPTH_STENCIL_DESC,
    pub InputLayout: D3D12_INPUT_LAYOUT_DESC,
    pub IBStripCutValue: D3D12_INDEX_BUFFER_STRIP_CUT_VALUE,
    pub PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE,
    pub NumRenderTargets: UINT,
    pub RTVFormats: [DXGI_FORMAT; 8],
    pub DSVFormat: DXGI_FORMAT,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub NodeMask: UINT,
    pub CachedPSO: D3D12_CACHED_PIPELINE_STATE,
    pub Flags: D3D12_PIPELINE_STATE_FLAGS,
}
impl Default for D3D12_GRAPHICS_PIPELINE_STATE_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_HEAP_DESC {
    pub SizeInBytes: UINT64,
    pub Properties: D3D12_HEAP_PROPERTIES,
    pub Alignment: UINT64,
    pub Flags: D3D12_HEAP_FLAGS,
}
pub type D3D12_HEAP_FLAGS = i32;
pub const D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES: D3D12_HEAP_FLAGS = 0;
pub const D3D12_HEAP_FLAG_ALLOW_DISPLAY: D3D12_HEAP_FLAGS = 8;
pub const D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS: D3D12_HEAP_FLAGS = 192;
pub const D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES: D3D12_HEAP_FLAGS = 68;
pub const D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES: D3D12_HEAP_FLAGS = 132;
pub const D3D12_HEAP_FLAG_ALLOW_SHADER_ATOMICS: D3D12_HEAP_FLAGS = 1024;
pub const D3D12_HEAP_FLAG_ALLOW_WRITE_WATCH: D3D12_HEAP_FLAGS = 512;
pub const D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT: D3D12_HEAP_FLAGS = 2048;
pub const D3D12_HEAP_FLAG_CREATE_NOT_ZEROED: D3D12_HEAP_FLAGS = 4096;
pub const D3D12_HEAP_FLAG_DENY_BUFFERS: D3D12_HEAP_FLAGS = 4;
pub const D3D12_HEAP_FLAG_DENY_NON_RT_DS_TEXTURES: D3D12_HEAP_FLAGS = 128;
pub const D3D12_HEAP_FLAG_DENY_RT_DS_TEXTURES: D3D12_HEAP_FLAGS = 64;
pub const D3D12_HEAP_FLAG_HARDWARE_PROTECTED: D3D12_HEAP_FLAGS = 256;
pub const D3D12_HEAP_FLAG_NONE: D3D12_HEAP_FLAGS = 0;
pub const D3D12_HEAP_FLAG_SHARED: D3D12_HEAP_FLAGS = 1;
pub const D3D12_HEAP_FLAG_SHARED_CROSS_ADAPTER: D3D12_HEAP_FLAGS = 32;
pub const D3D12_HEAP_FLAG_TOOLS_USE_MANUAL_WRITE_TRACKING: D3D12_HEAP_FLAGS = 8192;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_HEAP_PROPERTIES {
    pub Type: D3D12_HEAP_TYPE,
    pub CPUPageProperty: D3D12_CPU_PAGE_PROPERTY,
    pub MemoryPoolPreference: D3D12_MEMORY_POOL,
    pub CreationNodeMask: UINT,
    pub VisibleNodeMask: UINT,
}
pub type D3D12_HEAP_TYPE = i32;
pub const D3D12_HEAP_TYPE_CUSTOM: D3D12_HEAP_TYPE = 4;
pub const D3D12_HEAP_TYPE_DEFAULT: D3D12_HEAP_TYPE = 1;
pub const D3D12_HEAP_TYPE_GPU_UPLOAD: D3D12_HEAP_TYPE = 5;
pub const D3D12_HEAP_TYPE_READBACK: D3D12_HEAP_TYPE = 3;
pub const D3D12_HEAP_TYPE_UPLOAD: D3D12_HEAP_TYPE = 2;
pub type D3D12_INDEX_BUFFER_STRIP_CUT_VALUE = i32;
pub const D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0xFFFF: D3D12_INDEX_BUFFER_STRIP_CUT_VALUE = 1;
pub const D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0xFFFFFFFF: D3D12_INDEX_BUFFER_STRIP_CUT_VALUE = 2;
pub const D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_DISABLED: D3D12_INDEX_BUFFER_STRIP_CUT_VALUE = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDEX_BUFFER_VIEW {
    pub BufferLocation: D3D12_GPU_VIRTUAL_ADDRESS,
    pub SizeInBytes: UINT,
    pub Format: DXGI_FORMAT,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC {
    pub Type: D3D12_INDIRECT_ARGUMENT_TYPE,
    pub Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0,
}
impl Default for D3D12_INDIRECT_ARGUMENT_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_INDIRECT_ARGUMENT_DESC_0 {
    pub VertexBuffer: D3D12_INDIRECT_ARGUMENT_DESC_0_0,
    pub Constant: D3D12_INDIRECT_ARGUMENT_DESC_0_1,
    pub ConstantBufferView: D3D12_INDIRECT_ARGUMENT_DESC_0_2,
    pub ShaderResourceView: D3D12_INDIRECT_ARGUMENT_DESC_0_3,
    pub UnorderedAccessView: D3D12_INDIRECT_ARGUMENT_DESC_0_4,
    pub IncrementingConstant: D3D12_INDIRECT_ARGUMENT_DESC_0_5,
}
impl Default for D3D12_INDIRECT_ARGUMENT_DESC_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC_0_0 {
    pub Slot: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC_0_1 {
    pub RootParameterIndex: UINT,
    pub DestOffsetIn32BitValues: UINT,
    pub Num32BitValuesToSet: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC_0_2 {
    pub RootParameterIndex: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC_0_3 {
    pub RootParameterIndex: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC_0_4 {
    pub RootParameterIndex: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INDIRECT_ARGUMENT_DESC_0_5 {
    pub RootParameterIndex: UINT,
    pub DestOffsetIn32BitValues: UINT,
}
pub type D3D12_INDIRECT_ARGUMENT_TYPE = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INFO_QUEUE_FILTER {
    pub AllowList: D3D12_INFO_QUEUE_FILTER_DESC,
    pub DenyList: D3D12_INFO_QUEUE_FILTER_DESC,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_INFO_QUEUE_FILTER_DESC {
    pub NumCategories: UINT,
    pub pCategoryList: *mut D3D12_MESSAGE_CATEGORY,
    pub NumSeverities: UINT,
    pub pSeverityList: *mut D3D12_MESSAGE_SEVERITY,
    pub NumIDs: UINT,
    pub pIDList: *mut D3D12_MESSAGE_ID,
}
impl Default for D3D12_INFO_QUEUE_FILTER_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_INPUT_CLASSIFICATION = i32;
pub const D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA: D3D12_INPUT_CLASSIFICATION = 1;
pub const D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA: D3D12_INPUT_CLASSIFICATION = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_INPUT_ELEMENT_DESC {
    pub SemanticName: windows_core::PCSTR,
    pub SemanticIndex: UINT,
    pub Format: DXGI_FORMAT,
    pub InputSlot: UINT,
    pub AlignedByteOffset: UINT,
    pub InputSlotClass: D3D12_INPUT_CLASSIFICATION,
    pub InstanceDataStepRate: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_INPUT_LAYOUT_DESC {
    pub pInputElementDescs: *const D3D12_INPUT_ELEMENT_DESC,
    pub NumElements: UINT,
}
impl Default for D3D12_INPUT_LAYOUT_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_LOGIC_OP = i32;
pub const D3D12_LOGIC_OP_AND: D3D12_LOGIC_OP = 6;
pub const D3D12_LOGIC_OP_AND_INVERTED: D3D12_LOGIC_OP = 13;
pub const D3D12_LOGIC_OP_AND_REVERSE: D3D12_LOGIC_OP = 12;
pub const D3D12_LOGIC_OP_CLEAR: D3D12_LOGIC_OP = 0;
pub const D3D12_LOGIC_OP_COPY: D3D12_LOGIC_OP = 2;
pub const D3D12_LOGIC_OP_COPY_INVERTED: D3D12_LOGIC_OP = 3;
pub const D3D12_LOGIC_OP_EQUIV: D3D12_LOGIC_OP = 11;
pub const D3D12_LOGIC_OP_INVERT: D3D12_LOGIC_OP = 5;
pub const D3D12_LOGIC_OP_NAND: D3D12_LOGIC_OP = 7;
pub const D3D12_LOGIC_OP_NOOP: D3D12_LOGIC_OP = 4;
pub const D3D12_LOGIC_OP_NOR: D3D12_LOGIC_OP = 9;
pub const D3D12_LOGIC_OP_OR: D3D12_LOGIC_OP = 8;
pub const D3D12_LOGIC_OP_OR_INVERTED: D3D12_LOGIC_OP = 15;
pub const D3D12_LOGIC_OP_OR_REVERSE: D3D12_LOGIC_OP = 14;
pub const D3D12_LOGIC_OP_SET: D3D12_LOGIC_OP = 1;
pub const D3D12_LOGIC_OP_XOR: D3D12_LOGIC_OP = 10;
pub type D3D12_MEMORY_POOL = i32;
pub const D3D12_MEMORY_POOL_L0: D3D12_MEMORY_POOL = 1;
pub const D3D12_MEMORY_POOL_L1: D3D12_MEMORY_POOL = 2;
pub const D3D12_MEMORY_POOL_UNKNOWN: D3D12_MEMORY_POOL = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_MESSAGE {
    pub Category: D3D12_MESSAGE_CATEGORY,
    pub Severity: D3D12_MESSAGE_SEVERITY,
    pub ID: D3D12_MESSAGE_ID,
    pub pDescription: *const i8,
    pub DescriptionByteLength: SIZE_T,
}
impl Default for D3D12_MESSAGE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_MESSAGE_CATEGORY = i32;
pub type D3D12_MESSAGE_ID = i32;
pub type D3D12_MESSAGE_SEVERITY = i32;
pub const D3D12_MESSAGE_SEVERITY_CORRUPTION: D3D12_MESSAGE_SEVERITY = 0;
pub const D3D12_MESSAGE_SEVERITY_ERROR: D3D12_MESSAGE_SEVERITY = 1;
pub const D3D12_MESSAGE_SEVERITY_INFO: D3D12_MESSAGE_SEVERITY = 3;
pub const D3D12_MESSAGE_SEVERITY_MESSAGE: D3D12_MESSAGE_SEVERITY = 4;
pub const D3D12_MESSAGE_SEVERITY_WARNING: D3D12_MESSAGE_SEVERITY = 2;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_PACKED_MIP_INFO {
    pub NumStandardMips: UINT8,
    pub NumPackedMips: UINT8,
    pub NumTilesForPackedMips: UINT,
    pub StartTileIndexInOverallResource: UINT,
}
pub type D3D12_PIPELINE_STATE_FLAGS = i32;
pub const D3D12_PIPELINE_STATE_FLAG_DYNAMIC_DEPTH_BIAS: D3D12_PIPELINE_STATE_FLAGS = 4;
pub const D3D12_PIPELINE_STATE_FLAG_DYNAMIC_INDEX_BUFFER_STRIP_CUT: D3D12_PIPELINE_STATE_FLAGS = 8;
pub const D3D12_PIPELINE_STATE_FLAG_NONE: D3D12_PIPELINE_STATE_FLAGS = 0;
pub const D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG: D3D12_PIPELINE_STATE_FLAGS = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
    pub Offset: UINT64,
    pub Footprint: D3D12_SUBRESOURCE_FOOTPRINT,
}
pub type D3D12_PREDICATION_OP = i32;
pub type D3D12_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY;
pub type D3D12_PRIMITIVE_TOPOLOGY_TYPE = i32;
pub const D3D12_PRIMITIVE_TOPOLOGY_TYPE_LINE: D3D12_PRIMITIVE_TOPOLOGY_TYPE = 2;
pub const D3D12_PRIMITIVE_TOPOLOGY_TYPE_PATCH: D3D12_PRIMITIVE_TOPOLOGY_TYPE = 4;
pub const D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT: D3D12_PRIMITIVE_TOPOLOGY_TYPE = 1;
pub const D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE: D3D12_PRIMITIVE_TOPOLOGY_TYPE = 3;
pub const D3D12_PRIMITIVE_TOPOLOGY_TYPE_UNDEFINED: D3D12_PRIMITIVE_TOPOLOGY_TYPE = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_QUERY_HEAP_DESC {
    pub Type: D3D12_QUERY_HEAP_TYPE,
    pub Count: UINT,
    pub NodeMask: UINT,
}
pub type D3D12_QUERY_HEAP_TYPE = i32;
pub type D3D12_QUERY_TYPE = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RANGE {
    pub Begin: SIZE_T,
    pub End: SIZE_T,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_RASTERIZER_DESC {
    pub FillMode: D3D12_FILL_MODE,
    pub CullMode: D3D12_CULL_MODE,
    pub FrontCounterClockwise: windows_core::BOOL,
    pub DepthBias: INT,
    pub DepthBiasClamp: FLOAT,
    pub SlopeScaledDepthBias: FLOAT,
    pub DepthClipEnable: windows_core::BOOL,
    pub MultisampleEnable: windows_core::BOOL,
    pub AntialiasedLineEnable: windows_core::BOOL,
    pub ForcedSampleCount: UINT,
    pub ConservativeRaster: D3D12_CONSERVATIVE_RASTERIZATION_MODE,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV {
    pub Location: D3D12_GPU_VIRTUAL_ADDRESS,
}
pub type D3D12_RECT = RECT;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RENDER_TARGET_BLEND_DESC {
    pub BlendEnable: windows_core::BOOL,
    pub LogicOpEnable: windows_core::BOOL,
    pub SrcBlend: D3D12_BLEND,
    pub DestBlend: D3D12_BLEND,
    pub BlendOp: D3D12_BLEND_OP,
    pub SrcBlendAlpha: D3D12_BLEND,
    pub DestBlendAlpha: D3D12_BLEND,
    pub BlendOpAlpha: D3D12_BLEND_OP,
    pub LogicOp: D3D12_LOGIC_OP,
    pub RenderTargetWriteMask: UINT8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RENDER_TARGET_VIEW_DESC {
    pub Format: DXGI_FORMAT,
    pub ViewDimension: D3D12_RTV_DIMENSION,
    pub Anonymous: D3D12_RENDER_TARGET_VIEW_DESC_0,
}
impl Default for D3D12_RENDER_TARGET_VIEW_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_RENDER_TARGET_VIEW_DESC_0 {
    pub Buffer: D3D12_BUFFER_RTV,
    pub Texture1D: D3D12_TEX1D_RTV,
    pub Texture1DArray: D3D12_TEX1D_ARRAY_RTV,
    pub Texture2D: D3D12_TEX2D_RTV,
    pub Texture2DArray: D3D12_TEX2D_ARRAY_RTV,
    pub Texture2DMS: D3D12_TEX2DMS_RTV,
    pub Texture2DMSArray: D3D12_TEX2DMS_ARRAY_RTV,
    pub Texture3D: D3D12_TEX3D_RTV,
}
impl Default for D3D12_RENDER_TARGET_VIEW_DESC_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RESOURCE_ALIASING_BARRIER {
    pub pResourceBefore: core::mem::ManuallyDrop<Option<ID3D12Resource>>,
    pub pResourceAfter: core::mem::ManuallyDrop<Option<ID3D12Resource>>,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RESOURCE_ALLOCATION_INFO {
    pub SizeInBytes: UINT64,
    pub Alignment: UINT64,
}
#[repr(C)]
pub struct D3D12_RESOURCE_BARRIER {
    pub Type: D3D12_RESOURCE_BARRIER_TYPE,
    pub Flags: D3D12_RESOURCE_BARRIER_FLAGS,
    pub Anonymous: D3D12_RESOURCE_BARRIER_0,
}
impl Clone for D3D12_RESOURCE_BARRIER {
    fn clone(&self) -> Self {
        unsafe { core::mem::transmute_copy(self) }
    }
}
impl Default for D3D12_RESOURCE_BARRIER {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
pub union D3D12_RESOURCE_BARRIER_0 {
    pub Transition: core::mem::ManuallyDrop<D3D12_RESOURCE_TRANSITION_BARRIER>,
    pub Aliasing: core::mem::ManuallyDrop<D3D12_RESOURCE_ALIASING_BARRIER>,
    pub UAV: core::mem::ManuallyDrop<D3D12_RESOURCE_UAV_BARRIER>,
}
impl Clone for D3D12_RESOURCE_BARRIER_0 {
    fn clone(&self) -> Self {
        unsafe { core::mem::transmute_copy(self) }
    }
}
impl Default for D3D12_RESOURCE_BARRIER_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub const D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES: u32 = 4294967295;
pub type D3D12_RESOURCE_BARRIER_FLAGS = i32;
pub const D3D12_RESOURCE_BARRIER_FLAG_BEGIN_ONLY: D3D12_RESOURCE_BARRIER_FLAGS = 1;
pub const D3D12_RESOURCE_BARRIER_FLAG_END_ONLY: D3D12_RESOURCE_BARRIER_FLAGS = 2;
pub const D3D12_RESOURCE_BARRIER_FLAG_NONE: D3D12_RESOURCE_BARRIER_FLAGS = 0;
pub type D3D12_RESOURCE_BARRIER_TYPE = i32;
pub const D3D12_RESOURCE_BARRIER_TYPE_ALIASING: D3D12_RESOURCE_BARRIER_TYPE = 1;
pub const D3D12_RESOURCE_BARRIER_TYPE_TRANSITION: D3D12_RESOURCE_BARRIER_TYPE = 0;
pub const D3D12_RESOURCE_BARRIER_TYPE_UAV: D3D12_RESOURCE_BARRIER_TYPE = 2;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RESOURCE_DESC {
    pub Dimension: D3D12_RESOURCE_DIMENSION,
    pub Alignment: UINT64,
    pub Width: UINT64,
    pub Height: UINT,
    pub DepthOrArraySize: UINT16,
    pub MipLevels: UINT16,
    pub Format: DXGI_FORMAT,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub Layout: D3D12_TEXTURE_LAYOUT,
    pub Flags: D3D12_RESOURCE_FLAGS,
}
pub type D3D12_RESOURCE_DIMENSION = i32;
pub const D3D12_RESOURCE_DIMENSION_BUFFER: D3D12_RESOURCE_DIMENSION = 1;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE1D: D3D12_RESOURCE_DIMENSION = 2;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE2D: D3D12_RESOURCE_DIMENSION = 3;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE3D: D3D12_RESOURCE_DIMENSION = 4;
pub const D3D12_RESOURCE_DIMENSION_UNKNOWN: D3D12_RESOURCE_DIMENSION = 0;
pub type D3D12_RESOURCE_FLAGS = i32;
pub const D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER: D3D12_RESOURCE_FLAGS = 16;
pub const D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL: D3D12_RESOURCE_FLAGS = 2;
pub const D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET: D3D12_RESOURCE_FLAGS = 1;
pub const D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS: D3D12_RESOURCE_FLAGS = 32;
pub const D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS: D3D12_RESOURCE_FLAGS = 4;
pub const D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE: D3D12_RESOURCE_FLAGS = 8;
pub const D3D12_RESOURCE_FLAG_NONE: D3D12_RESOURCE_FLAGS = 0;
pub const D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE: D3D12_RESOURCE_FLAGS = 256;
pub const D3D12_RESOURCE_FLAG_USE_TIGHT_ALIGNMENT: D3D12_RESOURCE_FLAGS = 1024;
pub const D3D12_RESOURCE_FLAG_VIDEO_DECODE_REFERENCE_ONLY: D3D12_RESOURCE_FLAGS = 64;
pub const D3D12_RESOURCE_FLAG_VIDEO_ENCODE_REFERENCE_ONLY: D3D12_RESOURCE_FLAGS = 128;
pub type D3D12_RESOURCE_STATES = i32;
pub const D3D12_RESOURCE_STATE_ALL_SHADER_RESOURCE: D3D12_RESOURCE_STATES = 192;
pub const D3D12_RESOURCE_STATE_COMMON: D3D12_RESOURCE_STATES = 0;
pub const D3D12_RESOURCE_STATE_COPY_DEST: D3D12_RESOURCE_STATES = 1024;
pub const D3D12_RESOURCE_STATE_COPY_SOURCE: D3D12_RESOURCE_STATES = 2048;
pub const D3D12_RESOURCE_STATE_DEPTH_READ: D3D12_RESOURCE_STATES = 32;
pub const D3D12_RESOURCE_STATE_DEPTH_WRITE: D3D12_RESOURCE_STATES = 16;
pub const D3D12_RESOURCE_STATE_GENERIC_READ: D3D12_RESOURCE_STATES = 2755;
pub const D3D12_RESOURCE_STATE_INDEX_BUFFER: D3D12_RESOURCE_STATES = 2;
pub const D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT: D3D12_RESOURCE_STATES = 512;
pub const D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE: D3D12_RESOURCE_STATES = 64;
pub const D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE: D3D12_RESOURCE_STATES = 128;
pub const D3D12_RESOURCE_STATE_PREDICATION: D3D12_RESOURCE_STATES = 512;
pub const D3D12_RESOURCE_STATE_PRESENT: D3D12_RESOURCE_STATES = 0;
pub const D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE: D3D12_RESOURCE_STATES = 4194304;
pub const D3D12_RESOURCE_STATE_RENDER_TARGET: D3D12_RESOURCE_STATES = 4;
pub const D3D12_RESOURCE_STATE_RESERVED_INTERNAL_100000: D3D12_RESOURCE_STATES = 1048576;
pub const D3D12_RESOURCE_STATE_RESERVED_INTERNAL_4000: D3D12_RESOURCE_STATES = 16384;
pub const D3D12_RESOURCE_STATE_RESERVED_INTERNAL_40000000: D3D12_RESOURCE_STATES = 1073741824;
pub const D3D12_RESOURCE_STATE_RESERVED_INTERNAL_8000: D3D12_RESOURCE_STATES = 32768;
pub const D3D12_RESOURCE_STATE_RESERVED_INTERNAL_80000000: D3D12_RESOURCE_STATES = -2147483648;
pub const D3D12_RESOURCE_STATE_RESOLVE_DEST: D3D12_RESOURCE_STATES = 4096;
pub const D3D12_RESOURCE_STATE_RESOLVE_SOURCE: D3D12_RESOURCE_STATES = 8192;
pub const D3D12_RESOURCE_STATE_SHADING_RATE_SOURCE: D3D12_RESOURCE_STATES = 16777216;
pub const D3D12_RESOURCE_STATE_STREAM_OUT: D3D12_RESOURCE_STATES = 256;
pub const D3D12_RESOURCE_STATE_UNORDERED_ACCESS: D3D12_RESOURCE_STATES = 8;
pub const D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER: D3D12_RESOURCE_STATES = 1;
pub const D3D12_RESOURCE_STATE_VIDEO_DECODE_READ: D3D12_RESOURCE_STATES = 65536;
pub const D3D12_RESOURCE_STATE_VIDEO_DECODE_WRITE: D3D12_RESOURCE_STATES = 131072;
pub const D3D12_RESOURCE_STATE_VIDEO_ENCODE_READ: D3D12_RESOURCE_STATES = 2097152;
pub const D3D12_RESOURCE_STATE_VIDEO_ENCODE_WRITE: D3D12_RESOURCE_STATES = 8388608;
pub const D3D12_RESOURCE_STATE_VIDEO_PROCESS_READ: D3D12_RESOURCE_STATES = 262144;
pub const D3D12_RESOURCE_STATE_VIDEO_PROCESS_WRITE: D3D12_RESOURCE_STATES = 524288;
#[repr(C)]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
    pub pResource: core::mem::ManuallyDrop<Option<ID3D12Resource>>,
    pub Subresource: UINT,
    pub StateBefore: D3D12_RESOURCE_STATES,
    pub StateAfter: D3D12_RESOURCE_STATES,
}
#[repr(C)]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct D3D12_RESOURCE_UAV_BARRIER {
    pub pResource: core::mem::ManuallyDrop<Option<ID3D12Resource>>,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_ROOT_CONSTANTS {
    pub ShaderRegister: UINT,
    pub RegisterSpace: UINT,
    pub Num32BitValues: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_ROOT_DESCRIPTOR {
    pub ShaderRegister: UINT,
    pub RegisterSpace: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_ROOT_DESCRIPTOR_TABLE {
    pub NumDescriptorRanges: UINT,
    pub pDescriptorRanges: *const D3D12_DESCRIPTOR_RANGE,
}
impl Default for D3D12_ROOT_DESCRIPTOR_TABLE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_ROOT_PARAMETER {
    pub ParameterType: D3D12_ROOT_PARAMETER_TYPE,
    pub Anonymous: D3D12_ROOT_PARAMETER_0,
    pub ShaderVisibility: D3D12_SHADER_VISIBILITY,
}
impl Default for D3D12_ROOT_PARAMETER {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_ROOT_PARAMETER_0 {
    pub DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE,
    pub Constants: D3D12_ROOT_CONSTANTS,
    pub Descriptor: D3D12_ROOT_DESCRIPTOR,
}
impl Default for D3D12_ROOT_PARAMETER_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_ROOT_PARAMETER_TYPE = i32;
pub const D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS: D3D12_ROOT_PARAMETER_TYPE = 1;
pub const D3D12_ROOT_PARAMETER_TYPE_CBV: D3D12_ROOT_PARAMETER_TYPE = 2;
pub const D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE: D3D12_ROOT_PARAMETER_TYPE = 0;
pub const D3D12_ROOT_PARAMETER_TYPE_SRV: D3D12_ROOT_PARAMETER_TYPE = 3;
pub const D3D12_ROOT_PARAMETER_TYPE_UAV: D3D12_ROOT_PARAMETER_TYPE = 4;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_ROOT_SIGNATURE_DESC {
    pub NumParameters: UINT,
    pub pParameters: *const D3D12_ROOT_PARAMETER,
    pub NumStaticSamplers: UINT,
    pub pStaticSamplers: *const D3D12_STATIC_SAMPLER_DESC,
    pub Flags: D3D12_ROOT_SIGNATURE_FLAGS,
}
impl Default for D3D12_ROOT_SIGNATURE_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_ROOT_SIGNATURE_FLAGS = i32;
pub const D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT: D3D12_ROOT_SIGNATURE_FLAGS =
    1;
pub const D3D12_ROOT_SIGNATURE_FLAG_ALLOW_STREAM_OUTPUT: D3D12_ROOT_SIGNATURE_FLAGS = 64;
pub const D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED: D3D12_ROOT_SIGNATURE_FLAGS =
    1024;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_AMPLIFICATION_SHADER_ROOT_ACCESS:
    D3D12_ROOT_SIGNATURE_FLAGS = 256;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS: D3D12_ROOT_SIGNATURE_FLAGS = 8;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS: D3D12_ROOT_SIGNATURE_FLAGS =
    16;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS: D3D12_ROOT_SIGNATURE_FLAGS = 4;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_MESH_SHADER_ROOT_ACCESS: D3D12_ROOT_SIGNATURE_FLAGS = 512;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_PIXEL_SHADER_ROOT_ACCESS: D3D12_ROOT_SIGNATURE_FLAGS = 32;
pub const D3D12_ROOT_SIGNATURE_FLAG_DENY_VERTEX_SHADER_ROOT_ACCESS: D3D12_ROOT_SIGNATURE_FLAGS = 2;
pub const D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE: D3D12_ROOT_SIGNATURE_FLAGS = 128;
pub const D3D12_ROOT_SIGNATURE_FLAG_NONE: D3D12_ROOT_SIGNATURE_FLAGS = 0;
pub const D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED: D3D12_ROOT_SIGNATURE_FLAGS =
    2048;
pub type D3D12_RTV_DIMENSION = i32;
pub const D3D12_RTV_DIMENSION_BUFFER: D3D12_RTV_DIMENSION = 1;
pub const D3D12_RTV_DIMENSION_TEXTURE1D: D3D12_RTV_DIMENSION = 2;
pub const D3D12_RTV_DIMENSION_TEXTURE1DARRAY: D3D12_RTV_DIMENSION = 3;
pub const D3D12_RTV_DIMENSION_TEXTURE2D: D3D12_RTV_DIMENSION = 4;
pub const D3D12_RTV_DIMENSION_TEXTURE2DARRAY: D3D12_RTV_DIMENSION = 5;
pub const D3D12_RTV_DIMENSION_TEXTURE2DMS: D3D12_RTV_DIMENSION = 6;
pub const D3D12_RTV_DIMENSION_TEXTURE2DMSARRAY: D3D12_RTV_DIMENSION = 7;
pub const D3D12_RTV_DIMENSION_TEXTURE3D: D3D12_RTV_DIMENSION = 8;
pub const D3D12_RTV_DIMENSION_UNKNOWN: D3D12_RTV_DIMENSION = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct D3D12_SAMPLER_DESC {
    pub Filter: D3D12_FILTER,
    pub AddressU: D3D12_TEXTURE_ADDRESS_MODE,
    pub AddressV: D3D12_TEXTURE_ADDRESS_MODE,
    pub AddressW: D3D12_TEXTURE_ADDRESS_MODE,
    pub MipLODBias: FLOAT,
    pub MaxAnisotropy: UINT,
    pub ComparisonFunc: D3D12_COMPARISON_FUNC,
    pub BorderColor: [FLOAT; 4],
    pub MinLOD: FLOAT,
    pub MaxLOD: FLOAT,
}
impl Default for D3D12_SAMPLER_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_SHADER_BYTECODE {
    pub pShaderBytecode: *const core::ffi::c_void,
    pub BytecodeLength: SIZE_T,
}
impl Default for D3D12_SHADER_BYTECODE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_SHADER_RESOURCE_VIEW_DESC {
    pub Format: DXGI_FORMAT,
    pub ViewDimension: D3D12_SRV_DIMENSION,
    pub Shader4ComponentMapping: UINT,
    pub Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0,
}
impl Default for D3D12_SHADER_RESOURCE_VIEW_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
    pub Buffer: D3D12_BUFFER_SRV,
    pub Texture1D: D3D12_TEX1D_SRV,
    pub Texture1DArray: D3D12_TEX1D_ARRAY_SRV,
    pub Texture2D: D3D12_TEX2D_SRV,
    pub Texture2DArray: D3D12_TEX2D_ARRAY_SRV,
    pub Texture2DMS: D3D12_TEX2DMS_SRV,
    pub Texture2DMSArray: D3D12_TEX2DMS_ARRAY_SRV,
    pub Texture3D: D3D12_TEX3D_SRV,
    pub TextureCube: D3D12_TEXCUBE_SRV,
    pub TextureCubeArray: D3D12_TEXCUBE_ARRAY_SRV,
    pub RaytracingAccelerationStructure: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV,
}
impl Default for D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_SHADER_VISIBILITY = i32;
pub const D3D12_SHADER_VISIBILITY_ALL: D3D12_SHADER_VISIBILITY = 0;
pub const D3D12_SHADER_VISIBILITY_AMPLIFICATION: D3D12_SHADER_VISIBILITY = 6;
pub const D3D12_SHADER_VISIBILITY_DOMAIN: D3D12_SHADER_VISIBILITY = 3;
pub const D3D12_SHADER_VISIBILITY_GEOMETRY: D3D12_SHADER_VISIBILITY = 4;
pub const D3D12_SHADER_VISIBILITY_HULL: D3D12_SHADER_VISIBILITY = 2;
pub const D3D12_SHADER_VISIBILITY_MESH: D3D12_SHADER_VISIBILITY = 7;
pub const D3D12_SHADER_VISIBILITY_PIXEL: D3D12_SHADER_VISIBILITY = 5;
pub const D3D12_SHADER_VISIBILITY_VERTEX: D3D12_SHADER_VISIBILITY = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_SO_DECLARATION_ENTRY {
    pub Stream: UINT,
    pub SemanticName: windows_core::PCSTR,
    pub SemanticIndex: UINT,
    pub StartComponent: BYTE,
    pub ComponentCount: BYTE,
    pub OutputSlot: BYTE,
}
pub type D3D12_SRV_DIMENSION = i32;
pub const D3D12_SRV_DIMENSION_BUFFER: D3D12_SRV_DIMENSION = 1;
pub const D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE: D3D12_SRV_DIMENSION = 11;
pub const D3D12_SRV_DIMENSION_TEXTURE1D: D3D12_SRV_DIMENSION = 2;
pub const D3D12_SRV_DIMENSION_TEXTURE1DARRAY: D3D12_SRV_DIMENSION = 3;
pub const D3D12_SRV_DIMENSION_TEXTURE2D: D3D12_SRV_DIMENSION = 4;
pub const D3D12_SRV_DIMENSION_TEXTURE2DARRAY: D3D12_SRV_DIMENSION = 5;
pub const D3D12_SRV_DIMENSION_TEXTURE2DMS: D3D12_SRV_DIMENSION = 6;
pub const D3D12_SRV_DIMENSION_TEXTURE2DMSARRAY: D3D12_SRV_DIMENSION = 7;
pub const D3D12_SRV_DIMENSION_TEXTURE3D: D3D12_SRV_DIMENSION = 8;
pub const D3D12_SRV_DIMENSION_TEXTURECUBE: D3D12_SRV_DIMENSION = 9;
pub const D3D12_SRV_DIMENSION_TEXTURECUBEARRAY: D3D12_SRV_DIMENSION = 10;
pub const D3D12_SRV_DIMENSION_UNKNOWN: D3D12_SRV_DIMENSION = 0;
pub type D3D12_STATIC_BORDER_COLOR = i32;
pub const D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK: D3D12_STATIC_BORDER_COLOR = 1;
pub const D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK_UINT: D3D12_STATIC_BORDER_COLOR = 3;
pub const D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE: D3D12_STATIC_BORDER_COLOR = 2;
pub const D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE_UINT: D3D12_STATIC_BORDER_COLOR = 4;
pub const D3D12_STATIC_BORDER_COLOR_TRANSPARENT_BLACK: D3D12_STATIC_BORDER_COLOR = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_STATIC_SAMPLER_DESC {
    pub Filter: D3D12_FILTER,
    pub AddressU: D3D12_TEXTURE_ADDRESS_MODE,
    pub AddressV: D3D12_TEXTURE_ADDRESS_MODE,
    pub AddressW: D3D12_TEXTURE_ADDRESS_MODE,
    pub MipLODBias: FLOAT,
    pub MaxAnisotropy: UINT,
    pub ComparisonFunc: D3D12_COMPARISON_FUNC,
    pub BorderColor: D3D12_STATIC_BORDER_COLOR,
    pub MinLOD: FLOAT,
    pub MaxLOD: FLOAT,
    pub ShaderRegister: UINT,
    pub RegisterSpace: UINT,
    pub ShaderVisibility: D3D12_SHADER_VISIBILITY,
}
pub type D3D12_STENCIL_OP = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_STREAM_OUTPUT_BUFFER_VIEW {
    pub BufferLocation: D3D12_GPU_VIRTUAL_ADDRESS,
    pub SizeInBytes: UINT64,
    pub BufferFilledSizeLocation: D3D12_GPU_VIRTUAL_ADDRESS,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D3D12_STREAM_OUTPUT_DESC {
    pub pSODeclaration: *const D3D12_SO_DECLARATION_ENTRY,
    pub NumEntries: UINT,
    pub pBufferStrides: *const UINT,
    pub NumStrides: UINT,
    pub RasterizedStream: UINT,
}
impl Default for D3D12_STREAM_OUTPUT_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_SUBRESOURCE_FOOTPRINT {
    pub Format: DXGI_FORMAT,
    pub Width: UINT,
    pub Height: UINT,
    pub Depth: UINT,
    pub RowPitch: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_SUBRESOURCE_TILING {
    pub WidthInTiles: UINT,
    pub HeightInTiles: UINT16,
    pub DepthInTiles: UINT16,
    pub StartTileIndexInOverallResource: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX1D_ARRAY_DSV {
    pub MipSlice: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX1D_ARRAY_RTV {
    pub MipSlice: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEX1D_ARRAY_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX1D_ARRAY_UAV {
    pub MipSlice: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX1D_DSV {
    pub MipSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX1D_RTV {
    pub MipSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEX1D_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX1D_UAV {
    pub MipSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_ARRAY_DSV {
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_ARRAY_RTV {
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_ARRAY_SRV {
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_ARRAY_UAV {
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_DSV {
    pub UnusedField_NothingToDefine: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_RTV {
    pub UnusedField_NothingToDefine: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_SRV {
    pub UnusedField_NothingToDefine: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2DMS_UAV {
    pub UnusedField_NothingToDefine: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2D_ARRAY_DSV {
    pub MipSlice: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2D_ARRAY_RTV {
    pub MipSlice: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
    pub PlaneSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEX2D_ARRAY_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
    pub PlaneSlice: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2D_ARRAY_UAV {
    pub MipSlice: UINT,
    pub FirstArraySlice: UINT,
    pub ArraySize: UINT,
    pub PlaneSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2D_DSV {
    pub MipSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2D_RTV {
    pub MipSlice: UINT,
    pub PlaneSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEX2D_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub PlaneSlice: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX2D_UAV {
    pub MipSlice: UINT,
    pub PlaneSlice: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX3D_RTV {
    pub MipSlice: UINT,
    pub FirstWSlice: UINT,
    pub WSize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEX3D_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TEX3D_UAV {
    pub MipSlice: UINT,
    pub FirstWSlice: UINT,
    pub WSize: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEXCUBE_ARRAY_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub First2DArrayFace: UINT,
    pub NumCubes: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_TEXCUBE_SRV {
    pub MostDetailedMip: UINT,
    pub MipLevels: UINT,
    pub ResourceMinLODClamp: FLOAT,
}
pub type D3D12_TEXTURE_ADDRESS_MODE = i32;
pub const D3D12_TEXTURE_ADDRESS_MODE_BORDER: D3D12_TEXTURE_ADDRESS_MODE = 4;
pub const D3D12_TEXTURE_ADDRESS_MODE_CLAMP: D3D12_TEXTURE_ADDRESS_MODE = 3;
pub const D3D12_TEXTURE_ADDRESS_MODE_MIRROR: D3D12_TEXTURE_ADDRESS_MODE = 2;
pub const D3D12_TEXTURE_ADDRESS_MODE_MIRROR_ONCE: D3D12_TEXTURE_ADDRESS_MODE = 5;
pub const D3D12_TEXTURE_ADDRESS_MODE_WRAP: D3D12_TEXTURE_ADDRESS_MODE = 1;
#[repr(C)]
pub struct D3D12_TEXTURE_COPY_LOCATION {
    pub pResource: core::mem::ManuallyDrop<Option<ID3D12Resource>>,
    pub Type: D3D12_TEXTURE_COPY_TYPE,
    pub Anonymous: D3D12_TEXTURE_COPY_LOCATION_0,
}
impl Clone for D3D12_TEXTURE_COPY_LOCATION {
    fn clone(&self) -> Self {
        unsafe { core::mem::transmute_copy(self) }
    }
}
impl Default for D3D12_TEXTURE_COPY_LOCATION {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_TEXTURE_COPY_LOCATION_0 {
    pub PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    pub SubresourceIndex: UINT,
}
impl Default for D3D12_TEXTURE_COPY_LOCATION_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type D3D12_TEXTURE_COPY_TYPE = i32;
pub const D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT: D3D12_TEXTURE_COPY_TYPE = 1;
pub const D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX: D3D12_TEXTURE_COPY_TYPE = 0;
pub type D3D12_TEXTURE_LAYOUT = i32;
pub const D3D12_TEXTURE_LAYOUT_64KB_STANDARD_SWIZZLE: D3D12_TEXTURE_LAYOUT = 3;
pub const D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE: D3D12_TEXTURE_LAYOUT = 2;
pub const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: D3D12_TEXTURE_LAYOUT = 1;
pub const D3D12_TEXTURE_LAYOUT_UNKNOWN: D3D12_TEXTURE_LAYOUT = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TILED_RESOURCE_COORDINATE {
    pub X: UINT,
    pub Y: UINT,
    pub Z: UINT,
    pub Subresource: UINT,
}
pub type D3D12_TILE_COPY_FLAGS = i32;
pub type D3D12_TILE_MAPPING_FLAGS = i32;
pub type D3D12_TILE_RANGE_FLAGS = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TILE_REGION_SIZE {
    pub NumTiles: UINT,
    pub UseBox: windows_core::BOOL,
    pub Width: UINT,
    pub Height: UINT16,
    pub Depth: UINT16,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_TILE_SHAPE {
    pub WidthInTexels: UINT,
    pub HeightInTexels: UINT,
    pub DepthInTexels: UINT,
}
pub type D3D12_UAV_DIMENSION = i32;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_UNORDERED_ACCESS_VIEW_DESC {
    pub Format: DXGI_FORMAT,
    pub ViewDimension: D3D12_UAV_DIMENSION,
    pub Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0,
}
impl Default for D3D12_UNORDERED_ACCESS_VIEW_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
    pub Buffer: D3D12_BUFFER_UAV,
    pub Texture1D: D3D12_TEX1D_UAV,
    pub Texture1DArray: D3D12_TEX1D_ARRAY_UAV,
    pub Texture2D: D3D12_TEX2D_UAV,
    pub Texture2DArray: D3D12_TEX2D_ARRAY_UAV,
    pub Texture2DMS: D3D12_TEX2DMS_UAV,
    pub Texture2DMSArray: D3D12_TEX2DMS_ARRAY_UAV,
    pub Texture3D: D3D12_TEX3D_UAV,
}
impl Default for D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D12_VERTEX_BUFFER_VIEW {
    pub BufferLocation: D3D12_GPU_VIRTUAL_ADDRESS,
    pub SizeInBytes: UINT,
    pub StrideInBytes: UINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3D12_VIEWPORT {
    pub TopLeftX: FLOAT,
    pub TopLeftY: FLOAT,
    pub Width: FLOAT,
    pub Height: FLOAT,
    pub MinDepth: FLOAT,
    pub MaxDepth: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D3DCOLORVALUE {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
pub const D3DCOMPILE_DEBUG: i32 = 1;
pub const D3DCOMPILE_SKIP_OPTIMIZATION: i32 = 4;
pub type D3D_FEATURE_LEVEL = i32;
pub const D3D_FEATURE_LEVEL_10_0: D3D_FEATURE_LEVEL = 40960;
pub const D3D_FEATURE_LEVEL_10_1: D3D_FEATURE_LEVEL = 41216;
pub const D3D_FEATURE_LEVEL_11_0: D3D_FEATURE_LEVEL = 45056;
pub const D3D_FEATURE_LEVEL_11_1: D3D_FEATURE_LEVEL = 45312;
pub const D3D_FEATURE_LEVEL_12_0: D3D_FEATURE_LEVEL = 49152;
pub const D3D_FEATURE_LEVEL_12_1: D3D_FEATURE_LEVEL = 49408;
pub const D3D_FEATURE_LEVEL_12_2: D3D_FEATURE_LEVEL = 49664;
pub const D3D_FEATURE_LEVEL_1_0_CORE: D3D_FEATURE_LEVEL = 4096;
pub const D3D_FEATURE_LEVEL_1_0_GENERIC: D3D_FEATURE_LEVEL = 256;
pub const D3D_FEATURE_LEVEL_9_1: D3D_FEATURE_LEVEL = 37120;
pub const D3D_FEATURE_LEVEL_9_2: D3D_FEATURE_LEVEL = 37376;
pub const D3D_FEATURE_LEVEL_9_3: D3D_FEATURE_LEVEL = 37632;
pub const D3D_HIGHEST_SHADER_MODEL: D3D_SHADER_MODEL = 105;
pub type D3D_PRIMITIVE_TOPOLOGY = i32;
pub const D3D_PRIMITIVE_TOPOLOGY_10_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 42;
pub const D3D_PRIMITIVE_TOPOLOGY_11_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 43;
pub const D3D_PRIMITIVE_TOPOLOGY_12_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 44;
pub const D3D_PRIMITIVE_TOPOLOGY_13_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 45;
pub const D3D_PRIMITIVE_TOPOLOGY_14_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 46;
pub const D3D_PRIMITIVE_TOPOLOGY_15_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 47;
pub const D3D_PRIMITIVE_TOPOLOGY_16_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 48;
pub const D3D_PRIMITIVE_TOPOLOGY_17_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 49;
pub const D3D_PRIMITIVE_TOPOLOGY_18_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 50;
pub const D3D_PRIMITIVE_TOPOLOGY_19_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 51;
pub const D3D_PRIMITIVE_TOPOLOGY_1_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 33;
pub const D3D_PRIMITIVE_TOPOLOGY_20_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 52;
pub const D3D_PRIMITIVE_TOPOLOGY_21_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 53;
pub const D3D_PRIMITIVE_TOPOLOGY_22_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 54;
pub const D3D_PRIMITIVE_TOPOLOGY_23_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 55;
pub const D3D_PRIMITIVE_TOPOLOGY_24_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 56;
pub const D3D_PRIMITIVE_TOPOLOGY_25_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 57;
pub const D3D_PRIMITIVE_TOPOLOGY_26_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 58;
pub const D3D_PRIMITIVE_TOPOLOGY_27_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 59;
pub const D3D_PRIMITIVE_TOPOLOGY_28_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 60;
pub const D3D_PRIMITIVE_TOPOLOGY_29_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 61;
pub const D3D_PRIMITIVE_TOPOLOGY_2_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 34;
pub const D3D_PRIMITIVE_TOPOLOGY_30_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 62;
pub const D3D_PRIMITIVE_TOPOLOGY_31_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 63;
pub const D3D_PRIMITIVE_TOPOLOGY_32_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 64;
pub const D3D_PRIMITIVE_TOPOLOGY_3_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 35;
pub const D3D_PRIMITIVE_TOPOLOGY_4_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 36;
pub const D3D_PRIMITIVE_TOPOLOGY_5_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 37;
pub const D3D_PRIMITIVE_TOPOLOGY_6_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 38;
pub const D3D_PRIMITIVE_TOPOLOGY_7_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 39;
pub const D3D_PRIMITIVE_TOPOLOGY_8_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 40;
pub const D3D_PRIMITIVE_TOPOLOGY_9_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = 41;
pub const D3D_PRIMITIVE_TOPOLOGY_LINELIST: D3D_PRIMITIVE_TOPOLOGY = 2;
pub const D3D_PRIMITIVE_TOPOLOGY_LINELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = 10;
pub const D3D_PRIMITIVE_TOPOLOGY_LINESTRIP: D3D_PRIMITIVE_TOPOLOGY = 3;
pub const D3D_PRIMITIVE_TOPOLOGY_LINESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = 11;
pub const D3D_PRIMITIVE_TOPOLOGY_POINTLIST: D3D_PRIMITIVE_TOPOLOGY = 1;
pub const D3D_PRIMITIVE_TOPOLOGY_TRIANGLEFAN: D3D_PRIMITIVE_TOPOLOGY = 6;
pub const D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST: D3D_PRIMITIVE_TOPOLOGY = 4;
pub const D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = 12;
pub const D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP: D3D_PRIMITIVE_TOPOLOGY = 5;
pub const D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = 13;
pub const D3D_PRIMITIVE_TOPOLOGY_UNDEFINED: D3D_PRIMITIVE_TOPOLOGY = 0;
pub type D3D_ROOT_SIGNATURE_VERSION = i32;
pub const D3D_ROOT_SIGNATURE_VERSION_1: D3D_ROOT_SIGNATURE_VERSION = 1;
pub const D3D_ROOT_SIGNATURE_VERSION_1_0: D3D_ROOT_SIGNATURE_VERSION = 1;
pub const D3D_ROOT_SIGNATURE_VERSION_1_1: D3D_ROOT_SIGNATURE_VERSION = 2;
pub const D3D_ROOT_SIGNATURE_VERSION_1_2: D3D_ROOT_SIGNATURE_VERSION = 3;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct D3D_SHADER_MACRO {
    pub Name: windows_core::PCSTR,
    pub Definition: windows_core::PCSTR,
}
pub type D3D_SHADER_MODEL = i32;
pub const D3D_SHADER_MODEL_5_1: D3D_SHADER_MODEL = 81;
pub const D3D_SHADER_MODEL_6_0: D3D_SHADER_MODEL = 96;
pub const D3D_SHADER_MODEL_6_1: D3D_SHADER_MODEL = 97;
pub const D3D_SHADER_MODEL_6_2: D3D_SHADER_MODEL = 98;
pub const D3D_SHADER_MODEL_6_3: D3D_SHADER_MODEL = 99;
pub const D3D_SHADER_MODEL_6_4: D3D_SHADER_MODEL = 100;
pub const D3D_SHADER_MODEL_6_5: D3D_SHADER_MODEL = 101;
pub const D3D_SHADER_MODEL_6_6: D3D_SHADER_MODEL = 102;
pub const D3D_SHADER_MODEL_6_7: D3D_SHADER_MODEL = 103;
pub const D3D_SHADER_MODEL_6_8: D3D_SHADER_MODEL = 104;
pub const D3D_SHADER_MODEL_6_9: D3D_SHADER_MODEL = 105;
pub const D3D_SHADER_MODEL_NONE: D3D_SHADER_MODEL = 0;
pub type DPI_AWARENESS_CONTEXT = *mut DPI_AWARENESS_CONTEXT__;
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: DPI_AWARENESS_CONTEXT = -4 as _;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DPI_AWARENESS_CONTEXT__ {
    pub unused: i32,
}
pub type DWORD = u32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DXGI_ADAPTER_DESC {
    pub Description: [WCHAR; 128],
    pub VendorId: UINT,
    pub DeviceId: UINT,
    pub SubSysId: UINT,
    pub Revision: UINT,
    pub DedicatedVideoMemory: SIZE_T,
    pub DedicatedSystemMemory: SIZE_T,
    pub SharedSystemMemory: SIZE_T,
    pub AdapterLuid: LUID,
}
impl Default for DXGI_ADAPTER_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DXGI_ADAPTER_DESC1 {
    pub Description: [WCHAR; 128],
    pub VendorId: UINT,
    pub DeviceId: UINT,
    pub SubSysId: UINT,
    pub Revision: UINT,
    pub DedicatedVideoMemory: SIZE_T,
    pub DedicatedSystemMemory: SIZE_T,
    pub SharedSystemMemory: SIZE_T,
    pub AdapterLuid: LUID,
    pub Flags: UINT,
}
impl Default for DXGI_ADAPTER_DESC1 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type DXGI_ADAPTER_FLAG = i32;
pub const DXGI_ADAPTER_FLAG_FORCE_DWORD: DXGI_ADAPTER_FLAG = -1;
pub const DXGI_ADAPTER_FLAG_NONE: DXGI_ADAPTER_FLAG = 0;
pub const DXGI_ADAPTER_FLAG_REMOTE: DXGI_ADAPTER_FLAG = 1;
pub const DXGI_ADAPTER_FLAG_SOFTWARE: DXGI_ADAPTER_FLAG = 2;
pub type DXGI_ALPHA_MODE = i32;
pub const DXGI_ALPHA_MODE_FORCE_DWORD: DXGI_ALPHA_MODE = -1;
pub const DXGI_ALPHA_MODE_IGNORE: DXGI_ALPHA_MODE = 3;
pub const DXGI_ALPHA_MODE_PREMULTIPLIED: DXGI_ALPHA_MODE = 1;
pub const DXGI_ALPHA_MODE_STRAIGHT: DXGI_ALPHA_MODE = 2;
pub const DXGI_ALPHA_MODE_UNSPECIFIED: DXGI_ALPHA_MODE = 0;
pub type DXGI_COLOR_SPACE_TYPE = i32;
pub const DXGI_CREATE_FACTORY_DEBUG: i32 = 1;
pub const DXGI_ERROR_DEVICE_REMOVED: windows_core::HRESULT =
    windows_core::HRESULT(0x887A0005_u32 as _);
pub const DXGI_ERROR_DEVICE_RESET: windows_core::HRESULT =
    windows_core::HRESULT(0x887A0007_u32 as _);
pub const DXGI_ERROR_NOT_FOUND: windows_core::HRESULT = windows_core::HRESULT(0x887A0002_u32 as _);
pub type DXGI_FEATURE = i32;
pub const DXGI_FEATURE_PRESENT_ALLOW_TEARING: DXGI_FEATURE = 0;
pub type DXGI_FORMAT = i32;
pub const DXGI_FORMAT_420_OPAQUE: DXGI_FORMAT = 106;
pub const DXGI_FORMAT_A4B4G4R4_UNORM: DXGI_FORMAT = 191;
pub const DXGI_FORMAT_A8P8: DXGI_FORMAT = 114;
pub const DXGI_FORMAT_A8_UNORM: DXGI_FORMAT = 65;
pub const DXGI_FORMAT_AI44: DXGI_FORMAT = 111;
pub const DXGI_FORMAT_AYUV: DXGI_FORMAT = 100;
pub const DXGI_FORMAT_B4G4R4A4_UNORM: DXGI_FORMAT = 115;
pub const DXGI_FORMAT_B5G5R5A1_UNORM: DXGI_FORMAT = 86;
pub const DXGI_FORMAT_B5G6R5_UNORM: DXGI_FORMAT = 85;
pub const DXGI_FORMAT_B8G8R8A8_TYPELESS: DXGI_FORMAT = 90;
pub const DXGI_FORMAT_B8G8R8A8_UNORM: DXGI_FORMAT = 87;
pub const DXGI_FORMAT_B8G8R8A8_UNORM_SRGB: DXGI_FORMAT = 91;
pub const DXGI_FORMAT_B8G8R8X8_TYPELESS: DXGI_FORMAT = 92;
pub const DXGI_FORMAT_B8G8R8X8_UNORM: DXGI_FORMAT = 88;
pub const DXGI_FORMAT_B8G8R8X8_UNORM_SRGB: DXGI_FORMAT = 93;
pub const DXGI_FORMAT_BC1_TYPELESS: DXGI_FORMAT = 70;
pub const DXGI_FORMAT_BC1_UNORM: DXGI_FORMAT = 71;
pub const DXGI_FORMAT_BC1_UNORM_SRGB: DXGI_FORMAT = 72;
pub const DXGI_FORMAT_BC2_TYPELESS: DXGI_FORMAT = 73;
pub const DXGI_FORMAT_BC2_UNORM: DXGI_FORMAT = 74;
pub const DXGI_FORMAT_BC2_UNORM_SRGB: DXGI_FORMAT = 75;
pub const DXGI_FORMAT_BC3_TYPELESS: DXGI_FORMAT = 76;
pub const DXGI_FORMAT_BC3_UNORM: DXGI_FORMAT = 77;
pub const DXGI_FORMAT_BC3_UNORM_SRGB: DXGI_FORMAT = 78;
pub const DXGI_FORMAT_BC4_SNORM: DXGI_FORMAT = 81;
pub const DXGI_FORMAT_BC4_TYPELESS: DXGI_FORMAT = 79;
pub const DXGI_FORMAT_BC4_UNORM: DXGI_FORMAT = 80;
pub const DXGI_FORMAT_BC5_SNORM: DXGI_FORMAT = 84;
pub const DXGI_FORMAT_BC5_TYPELESS: DXGI_FORMAT = 82;
pub const DXGI_FORMAT_BC5_UNORM: DXGI_FORMAT = 83;
pub const DXGI_FORMAT_BC6H_SF16: DXGI_FORMAT = 96;
pub const DXGI_FORMAT_BC6H_TYPELESS: DXGI_FORMAT = 94;
pub const DXGI_FORMAT_BC6H_UF16: DXGI_FORMAT = 95;
pub const DXGI_FORMAT_BC7_TYPELESS: DXGI_FORMAT = 97;
pub const DXGI_FORMAT_BC7_UNORM: DXGI_FORMAT = 98;
pub const DXGI_FORMAT_BC7_UNORM_SRGB: DXGI_FORMAT = 99;
pub const DXGI_FORMAT_D16_UNORM: DXGI_FORMAT = 55;
pub const DXGI_FORMAT_D24_UNORM_S8_UINT: DXGI_FORMAT = 45;
pub const DXGI_FORMAT_D32_FLOAT: DXGI_FORMAT = 40;
pub const DXGI_FORMAT_D32_FLOAT_S8X24_UINT: DXGI_FORMAT = 20;
pub const DXGI_FORMAT_FORCE_UINT: DXGI_FORMAT = -1;
pub const DXGI_FORMAT_G8R8_G8B8_UNORM: DXGI_FORMAT = 69;
pub const DXGI_FORMAT_IA44: DXGI_FORMAT = 112;
pub const DXGI_FORMAT_NV11: DXGI_FORMAT = 110;
pub const DXGI_FORMAT_NV12: DXGI_FORMAT = 103;
pub const DXGI_FORMAT_P010: DXGI_FORMAT = 104;
pub const DXGI_FORMAT_P016: DXGI_FORMAT = 105;
pub const DXGI_FORMAT_P208: DXGI_FORMAT = 130;
pub const DXGI_FORMAT_P8: DXGI_FORMAT = 113;
pub const DXGI_FORMAT_R10G10B10A2_TYPELESS: DXGI_FORMAT = 23;
pub const DXGI_FORMAT_R10G10B10A2_UINT: DXGI_FORMAT = 25;
pub const DXGI_FORMAT_R10G10B10A2_UNORM: DXGI_FORMAT = 24;
pub const DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM: DXGI_FORMAT = 89;
pub const DXGI_FORMAT_R11G11B10_FLOAT: DXGI_FORMAT = 26;
pub const DXGI_FORMAT_R16G16B16A16_FLOAT: DXGI_FORMAT = 10;
pub const DXGI_FORMAT_R16G16B16A16_SINT: DXGI_FORMAT = 14;
pub const DXGI_FORMAT_R16G16B16A16_SNORM: DXGI_FORMAT = 13;
pub const DXGI_FORMAT_R16G16B16A16_TYPELESS: DXGI_FORMAT = 9;
pub const DXGI_FORMAT_R16G16B16A16_UINT: DXGI_FORMAT = 12;
pub const DXGI_FORMAT_R16G16B16A16_UNORM: DXGI_FORMAT = 11;
pub const DXGI_FORMAT_R16G16_FLOAT: DXGI_FORMAT = 34;
pub const DXGI_FORMAT_R16G16_SINT: DXGI_FORMAT = 38;
pub const DXGI_FORMAT_R16G16_SNORM: DXGI_FORMAT = 37;
pub const DXGI_FORMAT_R16G16_TYPELESS: DXGI_FORMAT = 33;
pub const DXGI_FORMAT_R16G16_UINT: DXGI_FORMAT = 36;
pub const DXGI_FORMAT_R16G16_UNORM: DXGI_FORMAT = 35;
pub const DXGI_FORMAT_R16_FLOAT: DXGI_FORMAT = 54;
pub const DXGI_FORMAT_R16_SINT: DXGI_FORMAT = 59;
pub const DXGI_FORMAT_R16_SNORM: DXGI_FORMAT = 58;
pub const DXGI_FORMAT_R16_TYPELESS: DXGI_FORMAT = 53;
pub const DXGI_FORMAT_R16_UINT: DXGI_FORMAT = 57;
pub const DXGI_FORMAT_R16_UNORM: DXGI_FORMAT = 56;
pub const DXGI_FORMAT_R1_UNORM: DXGI_FORMAT = 66;
pub const DXGI_FORMAT_R24G8_TYPELESS: DXGI_FORMAT = 44;
pub const DXGI_FORMAT_R24_UNORM_X8_TYPELESS: DXGI_FORMAT = 46;
pub const DXGI_FORMAT_R32G32B32A32_FLOAT: DXGI_FORMAT = 2;
pub const DXGI_FORMAT_R32G32B32A32_SINT: DXGI_FORMAT = 4;
pub const DXGI_FORMAT_R32G32B32A32_TYPELESS: DXGI_FORMAT = 1;
pub const DXGI_FORMAT_R32G32B32A32_UINT: DXGI_FORMAT = 3;
pub const DXGI_FORMAT_R32G32B32_FLOAT: DXGI_FORMAT = 6;
pub const DXGI_FORMAT_R32G32B32_SINT: DXGI_FORMAT = 8;
pub const DXGI_FORMAT_R32G32B32_TYPELESS: DXGI_FORMAT = 5;
pub const DXGI_FORMAT_R32G32B32_UINT: DXGI_FORMAT = 7;
pub const DXGI_FORMAT_R32G32_FLOAT: DXGI_FORMAT = 16;
pub const DXGI_FORMAT_R32G32_SINT: DXGI_FORMAT = 18;
pub const DXGI_FORMAT_R32G32_TYPELESS: DXGI_FORMAT = 15;
pub const DXGI_FORMAT_R32G32_UINT: DXGI_FORMAT = 17;
pub const DXGI_FORMAT_R32G8X24_TYPELESS: DXGI_FORMAT = 19;
pub const DXGI_FORMAT_R32_FLOAT: DXGI_FORMAT = 41;
pub const DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS: DXGI_FORMAT = 21;
pub const DXGI_FORMAT_R32_SINT: DXGI_FORMAT = 43;
pub const DXGI_FORMAT_R32_TYPELESS: DXGI_FORMAT = 39;
pub const DXGI_FORMAT_R32_UINT: DXGI_FORMAT = 42;
pub const DXGI_FORMAT_R8G8B8A8_SINT: DXGI_FORMAT = 32;
pub const DXGI_FORMAT_R8G8B8A8_SNORM: DXGI_FORMAT = 31;
pub const DXGI_FORMAT_R8G8B8A8_TYPELESS: DXGI_FORMAT = 27;
pub const DXGI_FORMAT_R8G8B8A8_UINT: DXGI_FORMAT = 30;
pub const DXGI_FORMAT_R8G8B8A8_UNORM: DXGI_FORMAT = 28;
pub const DXGI_FORMAT_R8G8B8A8_UNORM_SRGB: DXGI_FORMAT = 29;
pub const DXGI_FORMAT_R8G8_B8G8_UNORM: DXGI_FORMAT = 68;
pub const DXGI_FORMAT_R8G8_SINT: DXGI_FORMAT = 52;
pub const DXGI_FORMAT_R8G8_SNORM: DXGI_FORMAT = 51;
pub const DXGI_FORMAT_R8G8_TYPELESS: DXGI_FORMAT = 48;
pub const DXGI_FORMAT_R8G8_UINT: DXGI_FORMAT = 50;
pub const DXGI_FORMAT_R8G8_UNORM: DXGI_FORMAT = 49;
pub const DXGI_FORMAT_R8_SINT: DXGI_FORMAT = 64;
pub const DXGI_FORMAT_R8_SNORM: DXGI_FORMAT = 63;
pub const DXGI_FORMAT_R8_TYPELESS: DXGI_FORMAT = 60;
pub const DXGI_FORMAT_R8_UINT: DXGI_FORMAT = 62;
pub const DXGI_FORMAT_R8_UNORM: DXGI_FORMAT = 61;
pub const DXGI_FORMAT_R9G9B9E5_SHAREDEXP: DXGI_FORMAT = 67;
pub const DXGI_FORMAT_SAMPLER_FEEDBACK_MIN_MIP_OPAQUE: DXGI_FORMAT = 189;
pub const DXGI_FORMAT_SAMPLER_FEEDBACK_MIP_REGION_USED_OPAQUE: DXGI_FORMAT = 190;
pub const DXGI_FORMAT_UNKNOWN: DXGI_FORMAT = 0;
pub const DXGI_FORMAT_V208: DXGI_FORMAT = 131;
pub const DXGI_FORMAT_V408: DXGI_FORMAT = 132;
pub const DXGI_FORMAT_X24_TYPELESS_G8_UINT: DXGI_FORMAT = 47;
pub const DXGI_FORMAT_X32_TYPELESS_G8X24_UINT: DXGI_FORMAT = 22;
pub const DXGI_FORMAT_Y210: DXGI_FORMAT = 108;
pub const DXGI_FORMAT_Y216: DXGI_FORMAT = 109;
pub const DXGI_FORMAT_Y410: DXGI_FORMAT = 101;
pub const DXGI_FORMAT_Y416: DXGI_FORMAT = 102;
pub const DXGI_FORMAT_YUY2: DXGI_FORMAT = 107;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DXGI_FRAME_STATISTICS {
    pub PresentCount: UINT,
    pub PresentRefreshCount: UINT,
    pub SyncRefreshCount: UINT,
    pub SyncQPCTime: LARGE_INTEGER,
    pub SyncGPUTime: LARGE_INTEGER,
}
impl Default for DXGI_FRAME_STATISTICS {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type DXGI_GPU_PREFERENCE = i32;
pub const DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE: DXGI_GPU_PREFERENCE = 2;
pub const DXGI_GPU_PREFERENCE_MINIMUM_POWER: DXGI_GPU_PREFERENCE = 1;
pub const DXGI_GPU_PREFERENCE_UNSPECIFIED: DXGI_GPU_PREFERENCE = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DXGI_MATRIX_3X2_F {
    pub _11: FLOAT,
    pub _12: FLOAT,
    pub _21: FLOAT,
    pub _22: FLOAT,
    pub _31: FLOAT,
    pub _32: FLOAT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DXGI_MODE_DESC {
    pub Width: UINT,
    pub Height: UINT,
    pub RefreshRate: DXGI_RATIONAL,
    pub Format: DXGI_FORMAT,
    pub ScanlineOrdering: DXGI_MODE_SCANLINE_ORDER,
    pub Scaling: DXGI_MODE_SCALING,
}
pub type DXGI_MODE_ROTATION = i32;
pub type DXGI_MODE_SCALING = i32;
pub type DXGI_MODE_SCANLINE_ORDER = i32;
pub const DXGI_MWA_NO_ALT_ENTER: i32 = 2;
pub const DXGI_PRESENT_ALLOW_TEARING: u32 = 512;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DXGI_PRESENT_PARAMETERS {
    pub DirtyRectsCount: UINT,
    pub pDirtyRects: *mut RECT,
    pub pScrollRect: *mut RECT,
    pub pScrollOffset: *mut POINT,
}
impl Default for DXGI_PRESENT_PARAMETERS {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DXGI_RATIONAL {
    pub Numerator: UINT,
    pub Denominator: UINT,
}
pub type DXGI_RGBA = D3DCOLORVALUE;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DXGI_SAMPLE_DESC {
    pub Count: UINT,
    pub Quality: UINT,
}
pub type DXGI_SCALING = i32;
pub const DXGI_SCALING_ASPECT_RATIO_STRETCH: DXGI_SCALING = 2;
pub const DXGI_SCALING_NONE: DXGI_SCALING = 1;
pub const DXGI_SCALING_STRETCH: DXGI_SCALING = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DXGI_SWAP_CHAIN_DESC {
    pub BufferDesc: DXGI_MODE_DESC,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub BufferUsage: DXGI_USAGE,
    pub BufferCount: UINT,
    pub OutputWindow: HWND,
    pub Windowed: windows_core::BOOL,
    pub SwapEffect: DXGI_SWAP_EFFECT,
    pub Flags: UINT,
}
impl Default for DXGI_SWAP_CHAIN_DESC {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DXGI_SWAP_CHAIN_DESC1 {
    pub Width: UINT,
    pub Height: UINT,
    pub Format: DXGI_FORMAT,
    pub Stereo: windows_core::BOOL,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub BufferUsage: DXGI_USAGE,
    pub BufferCount: UINT,
    pub Scaling: DXGI_SCALING,
    pub SwapEffect: DXGI_SWAP_EFFECT,
    pub AlphaMode: DXGI_ALPHA_MODE,
    pub Flags: UINT,
}
pub type DXGI_SWAP_CHAIN_FLAG = i32;
pub const DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH: DXGI_SWAP_CHAIN_FLAG = 2;
pub const DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING: DXGI_SWAP_CHAIN_FLAG = 2048;
pub const DXGI_SWAP_CHAIN_FLAG_DISPLAY_ONLY: DXGI_SWAP_CHAIN_FLAG = 32;
pub const DXGI_SWAP_CHAIN_FLAG_FOREGROUND_LAYER: DXGI_SWAP_CHAIN_FLAG = 128;
pub const DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT: DXGI_SWAP_CHAIN_FLAG = 64;
pub const DXGI_SWAP_CHAIN_FLAG_FULLSCREEN_VIDEO: DXGI_SWAP_CHAIN_FLAG = 256;
pub const DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE: DXGI_SWAP_CHAIN_FLAG = 4;
pub const DXGI_SWAP_CHAIN_FLAG_HW_PROTECTED: DXGI_SWAP_CHAIN_FLAG = 1024;
pub const DXGI_SWAP_CHAIN_FLAG_NONPREROTATED: DXGI_SWAP_CHAIN_FLAG = 1;
pub const DXGI_SWAP_CHAIN_FLAG_RESTRICTED_CONTENT: DXGI_SWAP_CHAIN_FLAG = 8;
pub const DXGI_SWAP_CHAIN_FLAG_RESTRICTED_TO_ALL_HOLOGRAPHIC_DISPLAYS: DXGI_SWAP_CHAIN_FLAG = 4096;
pub const DXGI_SWAP_CHAIN_FLAG_RESTRICT_SHARED_RESOURCE_DRIVER: DXGI_SWAP_CHAIN_FLAG = 16;
pub const DXGI_SWAP_CHAIN_FLAG_USE_DEFAULT_COLOR_SPACE: DXGI_SWAP_CHAIN_FLAG = 32768;
pub const DXGI_SWAP_CHAIN_FLAG_YUV_VIDEO: DXGI_SWAP_CHAIN_FLAG = 512;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC {
    pub RefreshRate: DXGI_RATIONAL,
    pub ScanlineOrdering: DXGI_MODE_SCANLINE_ORDER,
    pub Scaling: DXGI_MODE_SCALING,
    pub Windowed: windows_core::BOOL,
}
pub type DXGI_SWAP_EFFECT = i32;
pub const DXGI_SWAP_EFFECT_DISCARD: DXGI_SWAP_EFFECT = 0;
pub const DXGI_SWAP_EFFECT_FLIP_DISCARD: DXGI_SWAP_EFFECT = 4;
pub const DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL: DXGI_SWAP_EFFECT = 3;
pub const DXGI_SWAP_EFFECT_SEQUENTIAL: DXGI_SWAP_EFFECT = 1;
pub type DXGI_USAGE = u32;
pub const DXGI_USAGE_RENDER_TARGET_OUTPUT: u32 = 32;
pub type FLOAT = f32;
pub const GUID_WICPixelFormat32bppRGBA: windows_core::GUID =
    windows_core::GUID::from_u128(0xf5c7ad2d_6a8d_43dd_a7a8_a29935261ae9);
pub const GWLP_USERDATA: i32 = -21;
pub type HANDLE = *mut core::ffi::c_void;
pub type HBITMAP = *mut HBITMAP__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HBITMAP__ {
    pub unused: i32,
}
pub type HBRUSH = *mut HBRUSH__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HBRUSH__ {
    pub unused: i32,
}
pub type HCURSOR = *mut HICON__;
pub type HICON = *mut HICON__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HICON__ {
    pub unused: i32,
}
pub type HINSTANCE = *mut HINSTANCE__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HINSTANCE__ {
    pub unused: i32,
}
pub type HMENU = *mut HMENU__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HMENU__ {
    pub unused: i32,
}
pub type HMODULE = *mut HINSTANCE__;
pub type HMONITOR = *mut HMONITOR__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HMONITOR__ {
    pub unused: i32,
}
pub type HPALETTE = *mut HPALETTE__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HPALETTE__ {
    pub unused: i32,
}
pub type HWND = *mut HWND__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HWND__ {
    pub unused: i32,
}
windows_core::imp::define_interface!(
    ID3D10Blob,
    ID3D10Blob_Vtbl,
    0x8ba5fb08_5195_40e2_ac58_0d989c3a0102
);
windows_core::imp::interface_hierarchy!(ID3D10Blob, windows_core::IUnknown);
impl ID3D10Blob {
    pub unsafe fn GetBufferPointer(&self) -> LPVOID {
        unsafe {
            (windows_core::Interface::vtable(self).GetBufferPointer)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetBufferSize(&self) -> SIZE_T {
        unsafe {
            (windows_core::Interface::vtable(self).GetBufferSize)(windows_core::Interface::as_raw(
                self,
            ))
        }
    }
}
#[repr(C)]
pub struct ID3D10Blob_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub GetBufferPointer: unsafe extern "system" fn(*mut core::ffi::c_void) -> LPVOID,
    pub GetBufferSize: unsafe extern "system" fn(*mut core::ffi::c_void) -> SIZE_T,
}
windows_core::imp::define_interface!(
    ID3D12CommandAllocator,
    ID3D12CommandAllocator_Vtbl,
    0x6102dee4_af59_4b09_b999_b44d73f09b24
);
impl core::ops::Deref for ID3D12CommandAllocator {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12CommandAllocator,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
impl ID3D12CommandAllocator {
    pub unsafe fn Reset(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Reset)(windows_core::Interface::as_raw(self))
        }
    }
}
#[repr(C)]
pub struct ID3D12CommandAllocator_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    pub Reset: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    ID3D12CommandList,
    ID3D12CommandList_Vtbl,
    0x7116d91c_e7e4_47ce_b8c6_ec8168f437e5
);
impl core::ops::Deref for ID3D12CommandList {
    type Target = ID3D12DeviceChild;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12CommandList,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild
);
impl ID3D12CommandList {
    pub unsafe fn GetType(&self) -> D3D12_COMMAND_LIST_TYPE {
        unsafe {
            (windows_core::Interface::vtable(self).GetType)(windows_core::Interface::as_raw(self))
        }
    }
}
#[repr(C)]
pub struct ID3D12CommandList_Vtbl {
    pub base__: ID3D12DeviceChild_Vtbl,
    pub GetType: unsafe extern "system" fn(*mut core::ffi::c_void) -> D3D12_COMMAND_LIST_TYPE,
}
windows_core::imp::define_interface!(
    ID3D12CommandQueue,
    ID3D12CommandQueue_Vtbl,
    0x0ec870a6_5d7e_4c22_8cfc_5baae07616ed
);
impl core::ops::Deref for ID3D12CommandQueue {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12CommandQueue,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
impl ID3D12CommandQueue {
    pub unsafe fn UpdateTileMappings<P0, P4>(
        &self,
        presource: P0,
        numresourceregions: UINT,
        presourceregionstartcoordinates: Option<*const D3D12_TILED_RESOURCE_COORDINATE>,
        presourceregionsizes: Option<*const D3D12_TILE_REGION_SIZE>,
        pheap: P4,
        numranges: UINT,
        prangeflags: Option<*const D3D12_TILE_RANGE_FLAGS>,
        pheaprangestartoffsets: Option<*const UINT>,
        prangetilecounts: Option<*const UINT>,
        flags: D3D12_TILE_MAPPING_FLAGS,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
        P4: windows_core::Param<ID3D12Heap>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).UpdateTileMappings)(
                windows_core::Interface::as_raw(self),
                presource.param().abi(),
                numresourceregions,
                presourceregionstartcoordinates.unwrap_or(core::mem::zeroed()) as _,
                presourceregionsizes.unwrap_or(core::mem::zeroed()) as _,
                pheap.param().abi(),
                numranges,
                prangeflags.unwrap_or(core::mem::zeroed()) as _,
                pheaprangestartoffsets.unwrap_or(core::mem::zeroed()) as _,
                prangetilecounts.unwrap_or(core::mem::zeroed()) as _,
                flags,
            );
        }
    }
    pub unsafe fn CopyTileMappings<P0, P2>(
        &self,
        pdstresource: P0,
        pdstregionstartcoordinate: *const D3D12_TILED_RESOURCE_COORDINATE,
        psrcresource: P2,
        psrcregionstartcoordinate: *const D3D12_TILED_RESOURCE_COORDINATE,
        pregionsize: *const D3D12_TILE_REGION_SIZE,
        flags: D3D12_TILE_MAPPING_FLAGS,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
        P2: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyTileMappings)(
                windows_core::Interface::as_raw(self),
                pdstresource.param().abi(),
                pdstregionstartcoordinate,
                psrcresource.param().abi(),
                psrcregionstartcoordinate,
                pregionsize,
                flags,
            );
        }
    }
    pub unsafe fn ExecuteCommandLists(
        &self,
        numcommandlists: UINT,
        ppcommandlists: *const Option<ID3D12CommandList>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).ExecuteCommandLists)(
                windows_core::Interface::as_raw(self),
                numcommandlists,
                ppcommandlists as _,
            );
        }
    }
    pub unsafe fn SetMarker(
        &self,
        metadata: UINT,
        pdata: Option<*const core::ffi::c_void>,
        size: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetMarker)(
                windows_core::Interface::as_raw(self),
                metadata,
                pdata.unwrap_or(core::mem::zeroed()) as _,
                size,
            );
        }
    }
    pub unsafe fn BeginEvent(
        &self,
        metadata: UINT,
        pdata: Option<*const core::ffi::c_void>,
        size: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).BeginEvent)(
                windows_core::Interface::as_raw(self),
                metadata,
                pdata.unwrap_or(core::mem::zeroed()) as _,
                size,
            );
        }
    }
    pub unsafe fn EndEvent(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).EndEvent)(windows_core::Interface::as_raw(self));
        }
    }
    pub unsafe fn Signal<P0>(&self, pfence: P0, value: UINT64) -> windows_core::HRESULT
    where
        P0: windows_core::Param<ID3D12Fence>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Signal)(
                windows_core::Interface::as_raw(self),
                pfence.param().abi(),
                value,
            )
        }
    }
    pub unsafe fn Wait<P0>(&self, pfence: P0, value: UINT64) -> windows_core::HRESULT
    where
        P0: windows_core::Param<ID3D12Fence>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Wait)(
                windows_core::Interface::as_raw(self),
                pfence.param().abi(),
                value,
            )
        }
    }
    pub unsafe fn GetTimestampFrequency(&self, pfrequency: *mut UINT64) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetTimestampFrequency)(
                windows_core::Interface::as_raw(self),
                pfrequency as _,
            )
        }
    }
    pub unsafe fn GetClockCalibration(
        &self,
        pgputimestamp: *mut UINT64,
        pcputimestamp: *mut UINT64,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetClockCalibration)(
                windows_core::Interface::as_raw(self),
                pgputimestamp as _,
                pcputimestamp as _,
            )
        }
    }
    pub unsafe fn GetDesc(&self) -> D3D12_COMMAND_QUEUE_DESC {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDesc)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            );
            result__
        }
    }
}
#[repr(C)]
pub struct ID3D12CommandQueue_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    pub UpdateTileMappings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        *const D3D12_TILED_RESOURCE_COORDINATE,
        *const D3D12_TILE_REGION_SIZE,
        *mut core::ffi::c_void,
        UINT,
        *const D3D12_TILE_RANGE_FLAGS,
        *const UINT,
        *const UINT,
        D3D12_TILE_MAPPING_FLAGS,
    ),
    pub CopyTileMappings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_TILED_RESOURCE_COORDINATE,
        *mut core::ffi::c_void,
        *const D3D12_TILED_RESOURCE_COORDINATE,
        *const D3D12_TILE_REGION_SIZE,
        D3D12_TILE_MAPPING_FLAGS,
    ),
    pub ExecuteCommandLists:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const *mut core::ffi::c_void),
    pub SetMarker:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const core::ffi::c_void, UINT),
    pub BeginEvent:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const core::ffi::c_void, UINT),
    pub EndEvent: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub Signal: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT64,
    ) -> windows_core::HRESULT,
    pub Wait: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT64,
    ) -> windows_core::HRESULT,
    pub GetTimestampFrequency:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT64) -> windows_core::HRESULT,
    pub GetClockCalibration: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut UINT64,
        *mut UINT64,
    ) -> windows_core::HRESULT,
    pub GetDesc: unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D12_COMMAND_QUEUE_DESC),
}
windows_core::imp::define_interface!(
    ID3D12CommandSignature,
    ID3D12CommandSignature_Vtbl,
    0xc36a797c_ec80_4f0a_8985_a7b2475082d1
);
impl core::ops::Deref for ID3D12CommandSignature {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12CommandSignature,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
#[repr(C)]
pub struct ID3D12CommandSignature_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
}
windows_core::imp::define_interface!(
    ID3D12Debug,
    ID3D12Debug_Vtbl,
    0x344488b7_6846_474b_b989_f027448245e0
);
windows_core::imp::interface_hierarchy!(ID3D12Debug, windows_core::IUnknown);
impl ID3D12Debug {
    pub unsafe fn EnableDebugLayer(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).EnableDebugLayer)(
                windows_core::Interface::as_raw(self),
            );
        }
    }
}
#[repr(C)]
pub struct ID3D12Debug_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub EnableDebugLayer: unsafe extern "system" fn(*mut core::ffi::c_void),
}
windows_core::imp::define_interface!(
    ID3D12DescriptorHeap,
    ID3D12DescriptorHeap_Vtbl,
    0x8efb471d_616c_4f49_90f7_127bb763fa51
);
impl core::ops::Deref for ID3D12DescriptorHeap {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12DescriptorHeap,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
impl ID3D12DescriptorHeap {
    pub unsafe fn GetDesc(&self) -> D3D12_DESCRIPTOR_HEAP_DESC {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDesc)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            );
            result__
        }
    }
    pub unsafe fn GetCPUDescriptorHandleForHeapStart(&self) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCPUDescriptorHandleForHeapStart)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            );
            result__
        }
    }
    pub unsafe fn GetGPUDescriptorHandleForHeapStart(&self) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetGPUDescriptorHandleForHeapStart)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            );
            result__
        }
    }
}
#[repr(C)]
pub struct ID3D12DescriptorHeap_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    pub GetDesc: unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D12_DESCRIPTOR_HEAP_DESC),
    pub GetCPUDescriptorHandleForHeapStart:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D12_CPU_DESCRIPTOR_HANDLE),
    pub GetGPUDescriptorHandleForHeapStart:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D12_GPU_DESCRIPTOR_HANDLE),
}
windows_core::imp::define_interface!(
    ID3D12Device,
    ID3D12Device_Vtbl,
    0x189819f1_1db6_4b57_be54_1821339b85f7
);
impl core::ops::Deref for ID3D12Device {
    type Target = ID3D12Object;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(ID3D12Device, windows_core::IUnknown, ID3D12Object);
impl ID3D12Device {
    pub unsafe fn GetNodeCount(&self) -> UINT {
        unsafe {
            (windows_core::Interface::vtable(self).GetNodeCount)(windows_core::Interface::as_raw(
                self,
            ))
        }
    }
    pub unsafe fn CreateCommandQueue<T>(
        &self,
        pdesc: *const D3D12_COMMAND_QUEUE_DESC,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateCommandQueue)(
                windows_core::Interface::as_raw(self),
                pdesc,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateCommandAllocator<T>(
        &self,
        r#type: D3D12_COMMAND_LIST_TYPE,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateCommandAllocator)(
                windows_core::Interface::as_raw(self),
                r#type,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateGraphicsPipelineState<T>(
        &self,
        pdesc: *const D3D12_GRAPHICS_PIPELINE_STATE_DESC,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateGraphicsPipelineState)(
                windows_core::Interface::as_raw(self),
                pdesc,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateComputePipelineState<T>(
        &self,
        pdesc: *const D3D12_COMPUTE_PIPELINE_STATE_DESC,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateComputePipelineState)(
                windows_core::Interface::as_raw(self),
                pdesc,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateCommandList<P2, P3, T>(
        &self,
        nodemask: UINT,
        r#type: D3D12_COMMAND_LIST_TYPE,
        pcommandallocator: P2,
        pinitialstate: P3,
    ) -> windows_core::Result<T>
    where
        P2: windows_core::Param<ID3D12CommandAllocator>,
        P3: windows_core::Param<ID3D12PipelineState>,
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateCommandList)(
                windows_core::Interface::as_raw(self),
                nodemask,
                r#type,
                pcommandallocator.param().abi(),
                pinitialstate.param().abi(),
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CheckFeatureSupport(
        &self,
        feature: D3D12_FEATURE,
        pfeaturesupportdata: *mut core::ffi::c_void,
        featuresupportdatasize: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CheckFeatureSupport)(
                windows_core::Interface::as_raw(self),
                feature,
                pfeaturesupportdata as _,
                featuresupportdatasize,
            )
        }
    }
    pub unsafe fn CreateDescriptorHeap<T>(
        &self,
        pdescriptorheapdesc: *const D3D12_DESCRIPTOR_HEAP_DESC,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateDescriptorHeap)(
                windows_core::Interface::as_raw(self),
                pdescriptorheapdesc,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetDescriptorHandleIncrementSize(
        &self,
        descriptorheaptype: D3D12_DESCRIPTOR_HEAP_TYPE,
    ) -> UINT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDescriptorHandleIncrementSize)(
                windows_core::Interface::as_raw(self),
                descriptorheaptype,
            )
        }
    }
    pub unsafe fn CreateRootSignature<T>(
        &self,
        nodemask: UINT,
        pblobwithrootsignature: *const core::ffi::c_void,
        bloblengthinbytes: SIZE_T,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateRootSignature)(
                windows_core::Interface::as_raw(self),
                nodemask,
                pblobwithrootsignature,
                bloblengthinbytes,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateConstantBufferView(
        &self,
        pdesc: Option<*const D3D12_CONSTANT_BUFFER_VIEW_DESC>,
        destdescriptor: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).CreateConstantBufferView)(
                windows_core::Interface::as_raw(self),
                pdesc.unwrap_or(core::mem::zeroed()) as _,
                destdescriptor,
            );
        }
    }
    pub unsafe fn CreateShaderResourceView<P0>(
        &self,
        presource: P0,
        pdesc: Option<*const D3D12_SHADER_RESOURCE_VIEW_DESC>,
        destdescriptor: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateShaderResourceView)(
                windows_core::Interface::as_raw(self),
                presource.param().abi(),
                pdesc.unwrap_or(core::mem::zeroed()) as _,
                destdescriptor,
            );
        }
    }
    pub unsafe fn CreateUnorderedAccessView<P0, P1>(
        &self,
        presource: P0,
        pcounterresource: P1,
        pdesc: Option<*const D3D12_UNORDERED_ACCESS_VIEW_DESC>,
        destdescriptor: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
        P1: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateUnorderedAccessView)(
                windows_core::Interface::as_raw(self),
                presource.param().abi(),
                pcounterresource.param().abi(),
                pdesc.unwrap_or(core::mem::zeroed()) as _,
                destdescriptor,
            );
        }
    }
    pub unsafe fn CreateRenderTargetView<P0>(
        &self,
        presource: P0,
        pdesc: Option<*const D3D12_RENDER_TARGET_VIEW_DESC>,
        destdescriptor: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateRenderTargetView)(
                windows_core::Interface::as_raw(self),
                presource.param().abi(),
                pdesc.unwrap_or(core::mem::zeroed()) as _,
                destdescriptor,
            );
        }
    }
    pub unsafe fn CreateDepthStencilView<P0>(
        &self,
        presource: P0,
        pdesc: Option<*const D3D12_DEPTH_STENCIL_VIEW_DESC>,
        destdescriptor: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateDepthStencilView)(
                windows_core::Interface::as_raw(self),
                presource.param().abi(),
                pdesc.unwrap_or(core::mem::zeroed()) as _,
                destdescriptor,
            );
        }
    }
    pub unsafe fn CreateSampler(
        &self,
        pdesc: *const D3D12_SAMPLER_DESC,
        destdescriptor: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).CreateSampler)(
                windows_core::Interface::as_raw(self),
                pdesc,
                destdescriptor,
            );
        }
    }
    pub unsafe fn CopyDescriptors(
        &self,
        numdestdescriptorranges: UINT,
        pdestdescriptorrangestarts: *const D3D12_CPU_DESCRIPTOR_HANDLE,
        pdestdescriptorrangesizes: Option<*const UINT>,
        numsrcdescriptorranges: UINT,
        psrcdescriptorrangestarts: *const D3D12_CPU_DESCRIPTOR_HANDLE,
        psrcdescriptorrangesizes: Option<*const UINT>,
        descriptorheapstype: D3D12_DESCRIPTOR_HEAP_TYPE,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).CopyDescriptors)(
                windows_core::Interface::as_raw(self),
                numdestdescriptorranges,
                pdestdescriptorrangestarts,
                pdestdescriptorrangesizes.unwrap_or(core::mem::zeroed()) as _,
                numsrcdescriptorranges,
                psrcdescriptorrangestarts,
                psrcdescriptorrangesizes.unwrap_or(core::mem::zeroed()) as _,
                descriptorheapstype,
            );
        }
    }
    pub unsafe fn CopyDescriptorsSimple(
        &self,
        numdescriptors: UINT,
        destdescriptorrangestart: D3D12_CPU_DESCRIPTOR_HANDLE,
        srcdescriptorrangestart: D3D12_CPU_DESCRIPTOR_HANDLE,
        descriptorheapstype: D3D12_DESCRIPTOR_HEAP_TYPE,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).CopyDescriptorsSimple)(
                windows_core::Interface::as_raw(self),
                numdescriptors,
                destdescriptorrangestart,
                srcdescriptorrangestart,
                descriptorheapstype,
            );
        }
    }
    pub unsafe fn GetResourceAllocationInfo(
        &self,
        visiblemask: UINT,
        numresourcedescs: UINT,
        presourcedescs: *const D3D12_RESOURCE_DESC,
    ) -> D3D12_RESOURCE_ALLOCATION_INFO {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetResourceAllocationInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
                visiblemask,
                numresourcedescs,
                presourcedescs,
            );
            result__
        }
    }
    pub unsafe fn GetCustomHeapProperties(
        &self,
        nodemask: UINT,
        heaptype: D3D12_HEAP_TYPE,
    ) -> D3D12_HEAP_PROPERTIES {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCustomHeapProperties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
                nodemask,
                heaptype,
            );
            result__
        }
    }
    pub unsafe fn CreateCommittedResource<T>(
        &self,
        pheapproperties: *const D3D12_HEAP_PROPERTIES,
        heapflags: D3D12_HEAP_FLAGS,
        pdesc: *const D3D12_RESOURCE_DESC,
        initialresourcestate: D3D12_RESOURCE_STATES,
        poptimizedclearvalue: Option<*const D3D12_CLEAR_VALUE>,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateCommittedResource)(
                windows_core::Interface::as_raw(self),
                pheapproperties,
                heapflags,
                pdesc,
                initialresourcestate,
                poptimizedclearvalue.unwrap_or(core::mem::zeroed()) as _,
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn CreateHeap<T>(
        &self,
        pdesc: *const D3D12_HEAP_DESC,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateHeap)(
                windows_core::Interface::as_raw(self),
                pdesc,
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn CreatePlacedResource<P0, T>(
        &self,
        pheap: P0,
        heapoffset: UINT64,
        pdesc: *const D3D12_RESOURCE_DESC,
        initialstate: D3D12_RESOURCE_STATES,
        poptimizedclearvalue: Option<*const D3D12_CLEAR_VALUE>,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ID3D12Heap>,
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreatePlacedResource)(
                windows_core::Interface::as_raw(self),
                pheap.param().abi(),
                heapoffset,
                pdesc,
                initialstate,
                poptimizedclearvalue.unwrap_or(core::mem::zeroed()) as _,
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn CreateReservedResource<T>(
        &self,
        pdesc: *const D3D12_RESOURCE_DESC,
        initialstate: D3D12_RESOURCE_STATES,
        poptimizedclearvalue: Option<*const D3D12_CLEAR_VALUE>,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateReservedResource)(
                windows_core::Interface::as_raw(self),
                pdesc,
                initialstate,
                poptimizedclearvalue.unwrap_or(core::mem::zeroed()) as _,
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn CreateSharedHandle<P0, P3>(
        &self,
        pobject: P0,
        pattributes: Option<*const SECURITY_ATTRIBUTES>,
        access: DWORD,
        name: P3,
        phandle: *mut HANDLE,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<ID3D12DeviceChild>,
        P3: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateSharedHandle)(
                windows_core::Interface::as_raw(self),
                pobject.param().abi(),
                pattributes.unwrap_or(core::mem::zeroed()) as _,
                access,
                name.param().abi(),
                phandle as _,
            )
        }
    }
    pub unsafe fn OpenSharedHandle<T>(
        &self,
        nthandle: HANDLE,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).OpenSharedHandle)(
                windows_core::Interface::as_raw(self),
                nthandle,
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn OpenSharedHandleByName<P0>(
        &self,
        name: P0,
        access: DWORD,
        pnthandle: *mut HANDLE,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).OpenSharedHandleByName)(
                windows_core::Interface::as_raw(self),
                name.param().abi(),
                access,
                pnthandle as _,
            )
        }
    }
    pub unsafe fn MakeResident(
        &self,
        numobjects: UINT,
        ppobjects: *const Option<ID3D12Pageable>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).MakeResident)(
                windows_core::Interface::as_raw(self),
                numobjects,
                ppobjects as _,
            )
        }
    }
    pub unsafe fn Evict(
        &self,
        numobjects: UINT,
        ppobjects: *const Option<ID3D12Pageable>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Evict)(
                windows_core::Interface::as_raw(self),
                numobjects,
                ppobjects as _,
            )
        }
    }
    pub unsafe fn CreateFence<T>(
        &self,
        initialvalue: UINT64,
        flags: D3D12_FENCE_FLAGS,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateFence)(
                windows_core::Interface::as_raw(self),
                initialvalue,
                flags,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetDeviceRemovedReason(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDeviceRemovedReason)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetCopyableFootprints(
        &self,
        presourcedesc: *const D3D12_RESOURCE_DESC,
        firstsubresource: UINT,
        numsubresources: UINT,
        baseoffset: UINT64,
        playouts: Option<*mut D3D12_PLACED_SUBRESOURCE_FOOTPRINT>,
        pnumrows: Option<*mut UINT>,
        prowsizeinbytes: Option<*mut UINT64>,
        ptotalbytes: Option<*mut UINT64>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).GetCopyableFootprints)(
                windows_core::Interface::as_raw(self),
                presourcedesc,
                firstsubresource,
                numsubresources,
                baseoffset,
                playouts.unwrap_or(core::mem::zeroed()) as _,
                pnumrows.unwrap_or(core::mem::zeroed()) as _,
                prowsizeinbytes.unwrap_or(core::mem::zeroed()) as _,
                ptotalbytes.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn CreateQueryHeap<T>(
        &self,
        pdesc: *const D3D12_QUERY_HEAP_DESC,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateQueryHeap)(
                windows_core::Interface::as_raw(self),
                pdesc,
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn SetStablePowerState(&self, enable: bool) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetStablePowerState)(
                windows_core::Interface::as_raw(self),
                enable.into(),
            )
        }
    }
    pub unsafe fn CreateCommandSignature<P1, T>(
        &self,
        pdesc: *const D3D12_COMMAND_SIGNATURE_DESC,
        prootsignature: P1,
        result__: *mut Option<T>,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<ID3D12RootSignature>,
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CreateCommandSignature)(
                windows_core::Interface::as_raw(self),
                pdesc,
                prootsignature.param().abi(),
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
    pub unsafe fn GetResourceTiling<P0>(
        &self,
        ptiledresource: P0,
        pnumtilesforentireresource: Option<*mut UINT>,
        ppackedmipdesc: Option<*mut D3D12_PACKED_MIP_INFO>,
        pstandardtileshapefornonpackedmips: Option<*mut D3D12_TILE_SHAPE>,
        pnumsubresourcetilings: Option<*mut UINT>,
        firstsubresourcetilingtoget: UINT,
        psubresourcetilingsfornonpackedmips: *mut D3D12_SUBRESOURCE_TILING,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).GetResourceTiling)(
                windows_core::Interface::as_raw(self),
                ptiledresource.param().abi(),
                pnumtilesforentireresource.unwrap_or(core::mem::zeroed()) as _,
                ppackedmipdesc.unwrap_or(core::mem::zeroed()) as _,
                pstandardtileshapefornonpackedmips.unwrap_or(core::mem::zeroed()) as _,
                pnumsubresourcetilings.unwrap_or(core::mem::zeroed()) as _,
                firstsubresourcetilingtoget,
                psubresourcetilingsfornonpackedmips as _,
            );
        }
    }
    pub unsafe fn GetAdapterLuid(&self) -> LUID {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAdapterLuid)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            );
            result__
        }
    }
}
#[repr(C)]
pub struct ID3D12Device_Vtbl {
    pub base__: ID3D12Object_Vtbl,
    pub GetNodeCount: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
    pub CreateCommandQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_COMMAND_QUEUE_DESC,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateCommandAllocator: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_COMMAND_LIST_TYPE,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateGraphicsPipelineState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_GRAPHICS_PIPELINE_STATE_DESC,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateComputePipelineState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_COMPUTE_PIPELINE_STATE_DESC,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateCommandList: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        D3D12_COMMAND_LIST_TYPE,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CheckFeatureSupport: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_FEATURE,
        *mut core::ffi::c_void,
        UINT,
    ) -> windows_core::HRESULT,
    pub CreateDescriptorHeap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_DESCRIPTOR_HEAP_DESC,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDescriptorHandleIncrementSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, D3D12_DESCRIPTOR_HEAP_TYPE) -> UINT,
    pub CreateRootSignature: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const core::ffi::c_void,
        SIZE_T,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateConstantBufferView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_CONSTANT_BUFFER_VIEW_DESC,
        D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub CreateShaderResourceView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_SHADER_RESOURCE_VIEW_DESC,
        D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub CreateUnorderedAccessView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_UNORDERED_ACCESS_VIEW_DESC,
        D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub CreateRenderTargetView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_RENDER_TARGET_VIEW_DESC,
        D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub CreateDepthStencilView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_DEPTH_STENCIL_VIEW_DESC,
        D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub CreateSampler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_SAMPLER_DESC,
        D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub CopyDescriptors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const D3D12_CPU_DESCRIPTOR_HANDLE,
        *const UINT,
        UINT,
        *const D3D12_CPU_DESCRIPTOR_HANDLE,
        *const UINT,
        D3D12_DESCRIPTOR_HEAP_TYPE,
    ),
    pub CopyDescriptorsSimple: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        D3D12_CPU_DESCRIPTOR_HANDLE,
        D3D12_CPU_DESCRIPTOR_HANDLE,
        D3D12_DESCRIPTOR_HEAP_TYPE,
    ),
    pub GetResourceAllocationInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut D3D12_RESOURCE_ALLOCATION_INFO,
        UINT,
        UINT,
        *const D3D12_RESOURCE_DESC,
    ),
    pub GetCustomHeapProperties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut D3D12_HEAP_PROPERTIES,
        UINT,
        D3D12_HEAP_TYPE,
    ),
    pub CreateCommittedResource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_HEAP_PROPERTIES,
        D3D12_HEAP_FLAGS,
        *const D3D12_RESOURCE_DESC,
        D3D12_RESOURCE_STATES,
        *const D3D12_CLEAR_VALUE,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateHeap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_HEAP_DESC,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreatePlacedResource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT64,
        *const D3D12_RESOURCE_DESC,
        D3D12_RESOURCE_STATES,
        *const D3D12_CLEAR_VALUE,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateReservedResource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_RESOURCE_DESC,
        D3D12_RESOURCE_STATES,
        *const D3D12_CLEAR_VALUE,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSharedHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const SECURITY_ATTRIBUTES,
        DWORD,
        windows_core::PCWSTR,
        *mut HANDLE,
    ) -> windows_core::HRESULT,
    pub OpenSharedHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HANDLE,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OpenSharedHandleByName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        DWORD,
        *mut HANDLE,
    ) -> windows_core::HRESULT,
    pub MakeResident: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Evict: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFence: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT64,
        D3D12_FENCE_FLAGS,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDeviceRemovedReason:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GetCopyableFootprints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_RESOURCE_DESC,
        UINT,
        UINT,
        UINT64,
        *mut D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
        *mut UINT,
        *mut UINT64,
        *mut UINT64,
    ),
    pub CreateQueryHeap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_QUERY_HEAP_DESC,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetStablePowerState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub CreateCommandSignature: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_COMMAND_SIGNATURE_DESC,
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetResourceTiling: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut UINT,
        *mut D3D12_PACKED_MIP_INFO,
        *mut D3D12_TILE_SHAPE,
        *mut UINT,
        UINT,
        *mut D3D12_SUBRESOURCE_TILING,
    ),
    pub GetAdapterLuid: unsafe extern "system" fn(*mut core::ffi::c_void, *mut LUID),
}
windows_core::imp::define_interface!(
    ID3D12DeviceChild,
    ID3D12DeviceChild_Vtbl,
    0x905db94b_a00c_4140_9df5_2b64ca9ea357
);
impl core::ops::Deref for ID3D12DeviceChild {
    type Target = ID3D12Object;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(ID3D12DeviceChild, windows_core::IUnknown, ID3D12Object);
impl ID3D12DeviceChild {
    pub unsafe fn GetDevice<T>(&self, result__: *mut Option<T>) -> windows_core::Result<()>
    where
        T: windows_core::Interface,
    {
        unsafe {
            (windows_core::Interface::vtable(self).GetDevice)(
                windows_core::Interface::as_raw(self),
                &T::IID,
                result__ as *mut _ as *mut _,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ID3D12DeviceChild_Vtbl {
    pub base__: ID3D12Object_Vtbl,
    pub GetDevice: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    ID3D12Fence,
    ID3D12Fence_Vtbl,
    0x0a753dcf_c4d8_4b91_adf6_be5a60d95a76
);
impl core::ops::Deref for ID3D12Fence {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12Fence,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
impl ID3D12Fence {
    pub unsafe fn GetCompletedValue(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetCompletedValue)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn SetEventOnCompletion(
        &self,
        value: UINT64,
        hevent: HANDLE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetEventOnCompletion)(
                windows_core::Interface::as_raw(self),
                value,
                hevent as _,
            )
        }
    }
    pub unsafe fn Signal(&self, value: UINT64) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Signal)(
                windows_core::Interface::as_raw(self),
                value,
            )
        }
    }
}
#[repr(C)]
pub struct ID3D12Fence_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    pub GetCompletedValue: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub SetEventOnCompletion:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT64, HANDLE) -> windows_core::HRESULT,
    pub Signal: unsafe extern "system" fn(*mut core::ffi::c_void, UINT64) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    ID3D12GraphicsCommandList,
    ID3D12GraphicsCommandList_Vtbl,
    0x5b160d0f_ac1b_4185_8ba8_b3ae42a5a455
);
impl core::ops::Deref for ID3D12GraphicsCommandList {
    type Target = ID3D12CommandList;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12GraphicsCommandList,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12CommandList
);
impl ID3D12GraphicsCommandList {
    pub unsafe fn Close(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
        }
    }
    pub unsafe fn Reset<P0, P1>(&self, pallocator: P0, pinitialstate: P1) -> windows_core::HRESULT
    where
        P0: windows_core::Param<ID3D12CommandAllocator>,
        P1: windows_core::Param<ID3D12PipelineState>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Reset)(
                windows_core::Interface::as_raw(self),
                pallocator.param().abi(),
                pinitialstate.param().abi(),
            )
        }
    }
    pub unsafe fn ClearState<P0>(&self, ppipelinestate: P0)
    where
        P0: windows_core::Param<ID3D12PipelineState>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ClearState)(
                windows_core::Interface::as_raw(self),
                ppipelinestate.param().abi(),
            );
        }
    }
    pub unsafe fn DrawInstanced(
        &self,
        vertexcountperinstance: UINT,
        instancecount: UINT,
        startvertexlocation: UINT,
        startinstancelocation: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).DrawInstanced)(
                windows_core::Interface::as_raw(self),
                vertexcountperinstance,
                instancecount,
                startvertexlocation,
                startinstancelocation,
            );
        }
    }
    pub unsafe fn DrawIndexedInstanced(
        &self,
        indexcountperinstance: UINT,
        instancecount: UINT,
        startindexlocation: UINT,
        basevertexlocation: INT,
        startinstancelocation: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).DrawIndexedInstanced)(
                windows_core::Interface::as_raw(self),
                indexcountperinstance,
                instancecount,
                startindexlocation,
                basevertexlocation,
                startinstancelocation,
            );
        }
    }
    pub unsafe fn Dispatch(
        &self,
        threadgroupcountx: UINT,
        threadgroupcounty: UINT,
        threadgroupcountz: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).Dispatch)(
                windows_core::Interface::as_raw(self),
                threadgroupcountx,
                threadgroupcounty,
                threadgroupcountz,
            );
        }
    }
    pub unsafe fn CopyBufferRegion<P0, P2>(
        &self,
        pdstbuffer: P0,
        dstoffset: UINT64,
        psrcbuffer: P2,
        srcoffset: UINT64,
        numbytes: UINT64,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
        P2: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyBufferRegion)(
                windows_core::Interface::as_raw(self),
                pdstbuffer.param().abi(),
                dstoffset,
                psrcbuffer.param().abi(),
                srcoffset,
                numbytes,
            );
        }
    }
    pub unsafe fn CopyTextureRegion(
        &self,
        pdst: *const D3D12_TEXTURE_COPY_LOCATION,
        dstx: UINT,
        dsty: UINT,
        dstz: UINT,
        psrc: *const D3D12_TEXTURE_COPY_LOCATION,
        psrcbox: Option<*const D3D12_BOX>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).CopyTextureRegion)(
                windows_core::Interface::as_raw(self),
                pdst,
                dstx,
                dsty,
                dstz,
                psrc,
                psrcbox.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn CopyResource<P0, P1>(&self, pdstresource: P0, psrcresource: P1)
    where
        P0: windows_core::Param<ID3D12Resource>,
        P1: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyResource)(
                windows_core::Interface::as_raw(self),
                pdstresource.param().abi(),
                psrcresource.param().abi(),
            );
        }
    }
    pub unsafe fn CopyTiles<P0, P3>(
        &self,
        ptiledresource: P0,
        ptileregionstartcoordinate: *const D3D12_TILED_RESOURCE_COORDINATE,
        ptileregionsize: *const D3D12_TILE_REGION_SIZE,
        pbuffer: P3,
        bufferstartoffsetinbytes: UINT64,
        flags: D3D12_TILE_COPY_FLAGS,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
        P3: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyTiles)(
                windows_core::Interface::as_raw(self),
                ptiledresource.param().abi(),
                ptileregionstartcoordinate,
                ptileregionsize,
                pbuffer.param().abi(),
                bufferstartoffsetinbytes,
                flags,
            );
        }
    }
    pub unsafe fn ResolveSubresource<P0, P2>(
        &self,
        pdstresource: P0,
        dstsubresource: UINT,
        psrcresource: P2,
        srcsubresource: UINT,
        format: DXGI_FORMAT,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
        P2: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ResolveSubresource)(
                windows_core::Interface::as_raw(self),
                pdstresource.param().abi(),
                dstsubresource,
                psrcresource.param().abi(),
                srcsubresource,
                format,
            );
        }
    }
    pub unsafe fn IASetPrimitiveTopology(&self, primitivetopology: D3D12_PRIMITIVE_TOPOLOGY) {
        unsafe {
            (windows_core::Interface::vtable(self).IASetPrimitiveTopology)(
                windows_core::Interface::as_raw(self),
                primitivetopology,
            );
        }
    }
    pub unsafe fn RSSetViewports(&self, numviewports: UINT, pviewports: *const D3D12_VIEWPORT) {
        unsafe {
            (windows_core::Interface::vtable(self).RSSetViewports)(
                windows_core::Interface::as_raw(self),
                numviewports,
                pviewports,
            );
        }
    }
    pub unsafe fn RSSetScissorRects(&self, numrects: UINT, prects: *const D3D12_RECT) {
        unsafe {
            (windows_core::Interface::vtable(self).RSSetScissorRects)(
                windows_core::Interface::as_raw(self),
                numrects,
                prects,
            );
        }
    }
    pub unsafe fn OMSetBlendFactor(&self, blendfactor: Option<*const FLOAT>) {
        unsafe {
            (windows_core::Interface::vtable(self).OMSetBlendFactor)(
                windows_core::Interface::as_raw(self),
                blendfactor.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn OMSetStencilRef(&self, stencilref: UINT) {
        unsafe {
            (windows_core::Interface::vtable(self).OMSetStencilRef)(
                windows_core::Interface::as_raw(self),
                stencilref,
            );
        }
    }
    pub unsafe fn SetPipelineState<P0>(&self, ppipelinestate: P0)
    where
        P0: windows_core::Param<ID3D12PipelineState>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPipelineState)(
                windows_core::Interface::as_raw(self),
                ppipelinestate.param().abi(),
            );
        }
    }
    pub unsafe fn ResourceBarrier(
        &self,
        numbarriers: UINT,
        pbarriers: *const D3D12_RESOURCE_BARRIER,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).ResourceBarrier)(
                windows_core::Interface::as_raw(self),
                numbarriers,
                pbarriers,
            );
        }
    }
    pub unsafe fn ExecuteBundle<P0>(&self, pcommandlist: P0)
    where
        P0: windows_core::Param<Self>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ExecuteBundle)(
                windows_core::Interface::as_raw(self),
                pcommandlist.param().abi(),
            );
        }
    }
    pub unsafe fn SetDescriptorHeaps(
        &self,
        numdescriptorheaps: UINT,
        ppdescriptorheaps: *const Option<ID3D12DescriptorHeap>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetDescriptorHeaps)(
                windows_core::Interface::as_raw(self),
                numdescriptorheaps,
                ppdescriptorheaps as _,
            );
        }
    }
    pub unsafe fn SetComputeRootSignature<P0>(&self, prootsignature: P0)
    where
        P0: windows_core::Param<ID3D12RootSignature>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRootSignature)(
                windows_core::Interface::as_raw(self),
                prootsignature.param().abi(),
            );
        }
    }
    pub unsafe fn SetGraphicsRootSignature<P0>(&self, prootsignature: P0)
    where
        P0: windows_core::Param<ID3D12RootSignature>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRootSignature)(
                windows_core::Interface::as_raw(self),
                prootsignature.param().abi(),
            );
        }
    }
    pub unsafe fn SetComputeRootDescriptorTable(
        &self,
        rootparameterindex: UINT,
        basedescriptor: D3D12_GPU_DESCRIPTOR_HANDLE,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRootDescriptorTable)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                basedescriptor,
            );
        }
    }
    pub unsafe fn SetGraphicsRootDescriptorTable(
        &self,
        rootparameterindex: UINT,
        basedescriptor: D3D12_GPU_DESCRIPTOR_HANDLE,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRootDescriptorTable)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                basedescriptor,
            );
        }
    }
    pub unsafe fn SetComputeRoot32BitConstant(
        &self,
        rootparameterindex: UINT,
        srcdata: UINT,
        destoffsetin32bitvalues: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRoot32BitConstant)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                srcdata,
                destoffsetin32bitvalues,
            );
        }
    }
    pub unsafe fn SetGraphicsRoot32BitConstant(
        &self,
        rootparameterindex: UINT,
        srcdata: UINT,
        destoffsetin32bitvalues: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRoot32BitConstant)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                srcdata,
                destoffsetin32bitvalues,
            );
        }
    }
    pub unsafe fn SetComputeRoot32BitConstants(
        &self,
        rootparameterindex: UINT,
        num32bitvaluestoset: UINT,
        psrcdata: *const core::ffi::c_void,
        destoffsetin32bitvalues: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRoot32BitConstants)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                num32bitvaluestoset,
                psrcdata,
                destoffsetin32bitvalues,
            );
        }
    }
    pub unsafe fn SetGraphicsRoot32BitConstants(
        &self,
        rootparameterindex: UINT,
        num32bitvaluestoset: UINT,
        psrcdata: *const core::ffi::c_void,
        destoffsetin32bitvalues: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRoot32BitConstants)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                num32bitvaluestoset,
                psrcdata,
                destoffsetin32bitvalues,
            );
        }
    }
    pub unsafe fn SetComputeRootConstantBufferView(
        &self,
        rootparameterindex: UINT,
        bufferlocation: D3D12_GPU_VIRTUAL_ADDRESS,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRootConstantBufferView)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                bufferlocation,
            );
        }
    }
    pub unsafe fn SetGraphicsRootConstantBufferView(
        &self,
        rootparameterindex: UINT,
        bufferlocation: D3D12_GPU_VIRTUAL_ADDRESS,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRootConstantBufferView)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                bufferlocation,
            );
        }
    }
    pub unsafe fn SetComputeRootShaderResourceView(
        &self,
        rootparameterindex: UINT,
        bufferlocation: D3D12_GPU_VIRTUAL_ADDRESS,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRootShaderResourceView)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                bufferlocation,
            );
        }
    }
    pub unsafe fn SetGraphicsRootShaderResourceView(
        &self,
        rootparameterindex: UINT,
        bufferlocation: D3D12_GPU_VIRTUAL_ADDRESS,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRootShaderResourceView)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                bufferlocation,
            );
        }
    }
    pub unsafe fn SetComputeRootUnorderedAccessView(
        &self,
        rootparameterindex: UINT,
        bufferlocation: D3D12_GPU_VIRTUAL_ADDRESS,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetComputeRootUnorderedAccessView)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                bufferlocation,
            );
        }
    }
    pub unsafe fn SetGraphicsRootUnorderedAccessView(
        &self,
        rootparameterindex: UINT,
        bufferlocation: D3D12_GPU_VIRTUAL_ADDRESS,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetGraphicsRootUnorderedAccessView)(
                windows_core::Interface::as_raw(self),
                rootparameterindex,
                bufferlocation,
            );
        }
    }
    pub unsafe fn IASetIndexBuffer(&self, pview: Option<*const D3D12_INDEX_BUFFER_VIEW>) {
        unsafe {
            (windows_core::Interface::vtable(self).IASetIndexBuffer)(
                windows_core::Interface::as_raw(self),
                pview.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn IASetVertexBuffers(
        &self,
        startslot: UINT,
        numviews: UINT,
        pviews: Option<*const D3D12_VERTEX_BUFFER_VIEW>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).IASetVertexBuffers)(
                windows_core::Interface::as_raw(self),
                startslot,
                numviews,
                pviews.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn SOSetTargets(
        &self,
        startslot: UINT,
        numviews: UINT,
        pviews: Option<*const D3D12_STREAM_OUTPUT_BUFFER_VIEW>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SOSetTargets)(
                windows_core::Interface::as_raw(self),
                startslot,
                numviews,
                pviews.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn OMSetRenderTargets(
        &self,
        numrendertargetdescriptors: UINT,
        prendertargetdescriptors: Option<*const D3D12_CPU_DESCRIPTOR_HANDLE>,
        rtssinglehandletodescriptorrange: bool,
        pdepthstencildescriptor: Option<*const D3D12_CPU_DESCRIPTOR_HANDLE>,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).OMSetRenderTargets)(
                windows_core::Interface::as_raw(self),
                numrendertargetdescriptors,
                prendertargetdescriptors.unwrap_or(core::mem::zeroed()) as _,
                rtssinglehandletodescriptorrange.into(),
                pdepthstencildescriptor.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn ClearDepthStencilView(
        &self,
        depthstencilview: D3D12_CPU_DESCRIPTOR_HANDLE,
        clearflags: D3D12_CLEAR_FLAGS,
        depth: FLOAT,
        stencil: UINT8,
        numrects: UINT,
        prects: *const D3D12_RECT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).ClearDepthStencilView)(
                windows_core::Interface::as_raw(self),
                depthstencilview,
                clearflags,
                depth,
                stencil,
                numrects,
                prects,
            );
        }
    }
    pub unsafe fn ClearRenderTargetView(
        &self,
        rendertargetview: D3D12_CPU_DESCRIPTOR_HANDLE,
        colorrgba: *const FLOAT,
        numrects: UINT,
        prects: *const D3D12_RECT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).ClearRenderTargetView)(
                windows_core::Interface::as_raw(self),
                rendertargetview,
                colorrgba,
                numrects,
                prects,
            );
        }
    }
    pub unsafe fn ClearUnorderedAccessViewUint<P2>(
        &self,
        viewgpuhandleincurrentheap: D3D12_GPU_DESCRIPTOR_HANDLE,
        viewcpuhandle: D3D12_CPU_DESCRIPTOR_HANDLE,
        presource: P2,
        values: *const UINT,
        numrects: UINT,
        prects: *const D3D12_RECT,
    ) where
        P2: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ClearUnorderedAccessViewUint)(
                windows_core::Interface::as_raw(self),
                viewgpuhandleincurrentheap,
                viewcpuhandle,
                presource.param().abi(),
                values,
                numrects,
                prects,
            );
        }
    }
    pub unsafe fn ClearUnorderedAccessViewFloat<P2>(
        &self,
        viewgpuhandleincurrentheap: D3D12_GPU_DESCRIPTOR_HANDLE,
        viewcpuhandle: D3D12_CPU_DESCRIPTOR_HANDLE,
        presource: P2,
        values: *const FLOAT,
        numrects: UINT,
        prects: *const D3D12_RECT,
    ) where
        P2: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ClearUnorderedAccessViewFloat)(
                windows_core::Interface::as_raw(self),
                viewgpuhandleincurrentheap,
                viewcpuhandle,
                presource.param().abi(),
                values,
                numrects,
                prects,
            );
        }
    }
    pub unsafe fn DiscardResource<P0>(
        &self,
        presource: P0,
        pregion: Option<*const D3D12_DISCARD_REGION>,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).DiscardResource)(
                windows_core::Interface::as_raw(self),
                presource.param().abi(),
                pregion.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn BeginQuery<P0>(&self, pqueryheap: P0, r#type: D3D12_QUERY_TYPE, index: UINT)
    where
        P0: windows_core::Param<ID3D12QueryHeap>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).BeginQuery)(
                windows_core::Interface::as_raw(self),
                pqueryheap.param().abi(),
                r#type,
                index,
            );
        }
    }
    pub unsafe fn EndQuery<P0>(&self, pqueryheap: P0, r#type: D3D12_QUERY_TYPE, index: UINT)
    where
        P0: windows_core::Param<ID3D12QueryHeap>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).EndQuery)(
                windows_core::Interface::as_raw(self),
                pqueryheap.param().abi(),
                r#type,
                index,
            );
        }
    }
    pub unsafe fn ResolveQueryData<P0, P4>(
        &self,
        pqueryheap: P0,
        r#type: D3D12_QUERY_TYPE,
        startindex: UINT,
        numqueries: UINT,
        pdestinationbuffer: P4,
        aligneddestinationbufferoffset: UINT64,
    ) where
        P0: windows_core::Param<ID3D12QueryHeap>,
        P4: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ResolveQueryData)(
                windows_core::Interface::as_raw(self),
                pqueryheap.param().abi(),
                r#type,
                startindex,
                numqueries,
                pdestinationbuffer.param().abi(),
                aligneddestinationbufferoffset,
            );
        }
    }
    pub unsafe fn SetPredication<P0>(
        &self,
        pbuffer: P0,
        alignedbufferoffset: UINT64,
        operation: D3D12_PREDICATION_OP,
    ) where
        P0: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPredication)(
                windows_core::Interface::as_raw(self),
                pbuffer.param().abi(),
                alignedbufferoffset,
                operation,
            );
        }
    }
    pub unsafe fn SetMarker(
        &self,
        metadata: UINT,
        pdata: Option<*const core::ffi::c_void>,
        size: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).SetMarker)(
                windows_core::Interface::as_raw(self),
                metadata,
                pdata.unwrap_or(core::mem::zeroed()) as _,
                size,
            );
        }
    }
    pub unsafe fn BeginEvent(
        &self,
        metadata: UINT,
        pdata: Option<*const core::ffi::c_void>,
        size: UINT,
    ) {
        unsafe {
            (windows_core::Interface::vtable(self).BeginEvent)(
                windows_core::Interface::as_raw(self),
                metadata,
                pdata.unwrap_or(core::mem::zeroed()) as _,
                size,
            );
        }
    }
    pub unsafe fn EndEvent(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).EndEvent)(windows_core::Interface::as_raw(self));
        }
    }
    pub unsafe fn ExecuteIndirect<P0, P2, P4>(
        &self,
        pcommandsignature: P0,
        maxcommandcount: UINT,
        pargumentbuffer: P2,
        argumentbufferoffset: UINT64,
        pcountbuffer: P4,
        countbufferoffset: UINT64,
    ) where
        P0: windows_core::Param<ID3D12CommandSignature>,
        P2: windows_core::Param<ID3D12Resource>,
        P4: windows_core::Param<ID3D12Resource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ExecuteIndirect)(
                windows_core::Interface::as_raw(self),
                pcommandsignature.param().abi(),
                maxcommandcount,
                pargumentbuffer.param().abi(),
                argumentbufferoffset,
                pcountbuffer.param().abi(),
                countbufferoffset,
            );
        }
    }
}
#[repr(C)]
pub struct ID3D12GraphicsCommandList_Vtbl {
    pub base__: ID3D12CommandList_Vtbl,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Reset: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClearState: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
    pub DrawInstanced: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT, UINT),
    pub DrawIndexedInstanced:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT, INT, UINT),
    pub Dispatch: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT),
    pub CopyBufferRegion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT64,
        *mut core::ffi::c_void,
        UINT64,
        UINT64,
    ),
    pub CopyTextureRegion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_TEXTURE_COPY_LOCATION,
        UINT,
        UINT,
        UINT,
        *const D3D12_TEXTURE_COPY_LOCATION,
        *const D3D12_BOX,
    ),
    pub CopyResource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ),
    pub CopyTiles: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_TILED_RESOURCE_COORDINATE,
        *const D3D12_TILE_REGION_SIZE,
        *mut core::ffi::c_void,
        UINT64,
        D3D12_TILE_COPY_FLAGS,
    ),
    pub ResolveSubresource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        *mut core::ffi::c_void,
        UINT,
        DXGI_FORMAT,
    ),
    pub IASetPrimitiveTopology:
        unsafe extern "system" fn(*mut core::ffi::c_void, D3D12_PRIMITIVE_TOPOLOGY),
    pub RSSetViewports:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const D3D12_VIEWPORT),
    pub RSSetScissorRects:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const D3D12_RECT),
    pub OMSetBlendFactor: unsafe extern "system" fn(*mut core::ffi::c_void, *const FLOAT),
    pub OMSetStencilRef: unsafe extern "system" fn(*mut core::ffi::c_void, UINT),
    pub SetPipelineState: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
    pub ResourceBarrier:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const D3D12_RESOURCE_BARRIER),
    pub ExecuteBundle: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
    pub SetDescriptorHeaps:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const *mut core::ffi::c_void),
    pub SetComputeRootSignature:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
    pub SetGraphicsRootSignature:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
    pub SetComputeRootDescriptorTable:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_DESCRIPTOR_HANDLE),
    pub SetGraphicsRootDescriptorTable:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_DESCRIPTOR_HANDLE),
    pub SetComputeRoot32BitConstant:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT),
    pub SetGraphicsRoot32BitConstant:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT),
    pub SetComputeRoot32BitConstants: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const core::ffi::c_void,
        UINT,
    ),
    pub SetGraphicsRoot32BitConstants: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const core::ffi::c_void,
        UINT,
    ),
    pub SetComputeRootConstantBufferView:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_VIRTUAL_ADDRESS),
    pub SetGraphicsRootConstantBufferView:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_VIRTUAL_ADDRESS),
    pub SetComputeRootShaderResourceView:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_VIRTUAL_ADDRESS),
    pub SetGraphicsRootShaderResourceView:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_VIRTUAL_ADDRESS),
    pub SetComputeRootUnorderedAccessView:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_VIRTUAL_ADDRESS),
    pub SetGraphicsRootUnorderedAccessView:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, D3D12_GPU_VIRTUAL_ADDRESS),
    pub IASetIndexBuffer:
        unsafe extern "system" fn(*mut core::ffi::c_void, *const D3D12_INDEX_BUFFER_VIEW),
    pub IASetVertexBuffers: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const D3D12_VERTEX_BUFFER_VIEW,
    ),
    pub SOSetTargets: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const D3D12_STREAM_OUTPUT_BUFFER_VIEW,
    ),
    pub OMSetRenderTargets: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const D3D12_CPU_DESCRIPTOR_HANDLE,
        windows_core::BOOL,
        *const D3D12_CPU_DESCRIPTOR_HANDLE,
    ),
    pub ClearDepthStencilView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_CPU_DESCRIPTOR_HANDLE,
        D3D12_CLEAR_FLAGS,
        FLOAT,
        UINT8,
        UINT,
        *const D3D12_RECT,
    ),
    pub ClearRenderTargetView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_CPU_DESCRIPTOR_HANDLE,
        *const FLOAT,
        UINT,
        *const D3D12_RECT,
    ),
    pub ClearUnorderedAccessViewUint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_GPU_DESCRIPTOR_HANDLE,
        D3D12_CPU_DESCRIPTOR_HANDLE,
        *mut core::ffi::c_void,
        *const UINT,
        UINT,
        *const D3D12_RECT,
    ),
    pub ClearUnorderedAccessViewFloat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_GPU_DESCRIPTOR_HANDLE,
        D3D12_CPU_DESCRIPTOR_HANDLE,
        *mut core::ffi::c_void,
        *const FLOAT,
        UINT,
        *const D3D12_RECT,
    ),
    pub DiscardResource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const D3D12_DISCARD_REGION,
    ),
    pub BeginQuery: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        D3D12_QUERY_TYPE,
        UINT,
    ),
    pub EndQuery: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        D3D12_QUERY_TYPE,
        UINT,
    ),
    pub ResolveQueryData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        D3D12_QUERY_TYPE,
        UINT,
        UINT,
        *mut core::ffi::c_void,
        UINT64,
    ),
    pub SetPredication: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT64,
        D3D12_PREDICATION_OP,
    ),
    pub SetMarker:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const core::ffi::c_void, UINT),
    pub BeginEvent:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const core::ffi::c_void, UINT),
    pub EndEvent: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub ExecuteIndirect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        *mut core::ffi::c_void,
        UINT64,
        *mut core::ffi::c_void,
        UINT64,
    ),
}
windows_core::imp::define_interface!(
    ID3D12Heap,
    ID3D12Heap_Vtbl,
    0x6b3b2502_6e51_45b3_90ee_9884265e8df3
);
impl core::ops::Deref for ID3D12Heap {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12Heap,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
#[repr(C)]
pub struct ID3D12Heap_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    GetDesc: usize,
}
windows_core::imp::define_interface!(
    ID3D12InfoQueue,
    ID3D12InfoQueue_Vtbl,
    0x0742a90b_c387_483f_b946_30a7e4e61458
);
windows_core::imp::interface_hierarchy!(ID3D12InfoQueue, windows_core::IUnknown);
impl ID3D12InfoQueue {
    pub unsafe fn SetMessageCountLimit(&self, messagecountlimit: UINT64) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetMessageCountLimit)(
                windows_core::Interface::as_raw(self),
                messagecountlimit,
            )
        }
    }
    pub unsafe fn ClearStoredMessages(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).ClearStoredMessages)(
                windows_core::Interface::as_raw(self),
            );
        }
    }
    pub unsafe fn GetMessage(
        &self,
        messageindex: UINT64,
        pmessage: Option<*mut D3D12_MESSAGE>,
        pmessagebytelength: *mut SIZE_T,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetMessage)(
                windows_core::Interface::as_raw(self),
                messageindex,
                pmessage.unwrap_or(core::mem::zeroed()) as _,
                pmessagebytelength as _,
            )
        }
    }
    pub unsafe fn GetNumMessagesAllowedByStorageFilter(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetNumMessagesAllowedByStorageFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetNumMessagesDeniedByStorageFilter(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetNumMessagesDeniedByStorageFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetNumStoredMessages(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetNumStoredMessages)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetNumStoredMessagesAllowedByRetrievalFilter(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetNumStoredMessagesAllowedByRetrievalFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetNumMessagesDiscardedByMessageCountLimit(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetNumMessagesDiscardedByMessageCountLimit)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetMessageCountLimit(&self) -> UINT64 {
        unsafe {
            (windows_core::Interface::vtable(self).GetMessageCountLimit)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn AddStorageFilterEntries(
        &self,
        pfilter: *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).AddStorageFilterEntries)(
                windows_core::Interface::as_raw(self),
                pfilter,
            )
        }
    }
    pub unsafe fn GetStorageFilter(
        &self,
        pfilter: Option<*mut D3D12_INFO_QUEUE_FILTER>,
        pfilterbytelength: *mut SIZE_T,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetStorageFilter)(
                windows_core::Interface::as_raw(self),
                pfilter.unwrap_or(core::mem::zeroed()) as _,
                pfilterbytelength as _,
            )
        }
    }
    pub unsafe fn ClearStorageFilter(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).ClearStorageFilter)(
                windows_core::Interface::as_raw(self),
            );
        }
    }
    pub unsafe fn PushEmptyStorageFilter(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).PushEmptyStorageFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn PushCopyOfStorageFilter(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).PushCopyOfStorageFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn PushStorageFilter(
        &self,
        pfilter: *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).PushStorageFilter)(
                windows_core::Interface::as_raw(self),
                pfilter,
            )
        }
    }
    pub unsafe fn PopStorageFilter(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).PopStorageFilter)(
                windows_core::Interface::as_raw(self),
            );
        }
    }
    pub unsafe fn GetStorageFilterStackSize(&self) -> UINT {
        unsafe {
            (windows_core::Interface::vtable(self).GetStorageFilterStackSize)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn AddRetrievalFilterEntries(
        &self,
        pfilter: *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).AddRetrievalFilterEntries)(
                windows_core::Interface::as_raw(self),
                pfilter,
            )
        }
    }
    pub unsafe fn GetRetrievalFilter(
        &self,
        pfilter: Option<*mut D3D12_INFO_QUEUE_FILTER>,
        pfilterbytelength: *mut SIZE_T,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetRetrievalFilter)(
                windows_core::Interface::as_raw(self),
                pfilter.unwrap_or(core::mem::zeroed()) as _,
                pfilterbytelength as _,
            )
        }
    }
    pub unsafe fn ClearRetrievalFilter(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).ClearRetrievalFilter)(
                windows_core::Interface::as_raw(self),
            );
        }
    }
    pub unsafe fn PushEmptyRetrievalFilter(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).PushEmptyRetrievalFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn PushCopyOfRetrievalFilter(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).PushCopyOfRetrievalFilter)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn PushRetrievalFilter(
        &self,
        pfilter: *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).PushRetrievalFilter)(
                windows_core::Interface::as_raw(self),
                pfilter,
            )
        }
    }
    pub unsafe fn PopRetrievalFilter(&self) {
        unsafe {
            (windows_core::Interface::vtable(self).PopRetrievalFilter)(
                windows_core::Interface::as_raw(self),
            );
        }
    }
    pub unsafe fn GetRetrievalFilterStackSize(&self) -> UINT {
        unsafe {
            (windows_core::Interface::vtable(self).GetRetrievalFilterStackSize)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn AddMessage<P3>(
        &self,
        category: D3D12_MESSAGE_CATEGORY,
        severity: D3D12_MESSAGE_SEVERITY,
        id: D3D12_MESSAGE_ID,
        pdescription: P3,
    ) -> windows_core::HRESULT
    where
        P3: windows_core::Param<windows_core::PCSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AddMessage)(
                windows_core::Interface::as_raw(self),
                category,
                severity,
                id,
                pdescription.param().abi(),
            )
        }
    }
    pub unsafe fn AddApplicationMessage<P1>(
        &self,
        severity: D3D12_MESSAGE_SEVERITY,
        pdescription: P1,
    ) -> windows_core::HRESULT
    where
        P1: windows_core::Param<windows_core::PCSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AddApplicationMessage)(
                windows_core::Interface::as_raw(self),
                severity,
                pdescription.param().abi(),
            )
        }
    }
    pub unsafe fn SetBreakOnCategory(
        &self,
        category: D3D12_MESSAGE_CATEGORY,
        benable: bool,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBreakOnCategory)(
                windows_core::Interface::as_raw(self),
                category,
                benable.into(),
            )
        }
    }
    pub unsafe fn SetBreakOnSeverity(
        &self,
        severity: D3D12_MESSAGE_SEVERITY,
        benable: bool,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBreakOnSeverity)(
                windows_core::Interface::as_raw(self),
                severity,
                benable.into(),
            )
        }
    }
    pub unsafe fn SetBreakOnID(
        &self,
        id: D3D12_MESSAGE_ID,
        benable: bool,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBreakOnID)(
                windows_core::Interface::as_raw(self),
                id,
                benable.into(),
            )
        }
    }
    pub unsafe fn GetBreakOnCategory(
        &self,
        category: D3D12_MESSAGE_CATEGORY,
    ) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).GetBreakOnCategory)(
                windows_core::Interface::as_raw(self),
                category,
            )
        }
    }
    pub unsafe fn GetBreakOnSeverity(
        &self,
        severity: D3D12_MESSAGE_SEVERITY,
    ) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).GetBreakOnSeverity)(
                windows_core::Interface::as_raw(self),
                severity,
            )
        }
    }
    pub unsafe fn GetBreakOnID(&self, id: D3D12_MESSAGE_ID) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).GetBreakOnID)(
                windows_core::Interface::as_raw(self),
                id,
            )
        }
    }
    pub unsafe fn SetMuteDebugOutput(&self, bmute: bool) {
        unsafe {
            (windows_core::Interface::vtable(self).SetMuteDebugOutput)(
                windows_core::Interface::as_raw(self),
                bmute.into(),
            );
        }
    }
    pub unsafe fn GetMuteDebugOutput(&self) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).GetMuteDebugOutput)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
}
#[repr(C)]
pub struct ID3D12InfoQueue_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub SetMessageCountLimit:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT64) -> windows_core::HRESULT,
    pub ClearStoredMessages: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub GetMessage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT64,
        *mut D3D12_MESSAGE,
        *mut SIZE_T,
    ) -> windows_core::HRESULT,
    pub GetNumMessagesAllowedByStorageFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub GetNumMessagesDeniedByStorageFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub GetNumStoredMessages: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub GetNumStoredMessagesAllowedByRetrievalFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub GetNumMessagesDiscardedByMessageCountLimit:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub GetMessageCountLimit: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT64,
    pub AddStorageFilterEntries: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT,
    pub GetStorageFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut D3D12_INFO_QUEUE_FILTER,
        *mut SIZE_T,
    ) -> windows_core::HRESULT,
    pub ClearStorageFilter: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub PushEmptyStorageFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub PushCopyOfStorageFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub PushStorageFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT,
    pub PopStorageFilter: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub GetStorageFilterStackSize: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
    pub AddRetrievalFilterEntries: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT,
    pub GetRetrievalFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut D3D12_INFO_QUEUE_FILTER,
        *mut SIZE_T,
    ) -> windows_core::HRESULT,
    pub ClearRetrievalFilter: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub PushEmptyRetrievalFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub PushCopyOfRetrievalFilter:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub PushRetrievalFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D3D12_INFO_QUEUE_FILTER,
    ) -> windows_core::HRESULT,
    pub PopRetrievalFilter: unsafe extern "system" fn(*mut core::ffi::c_void),
    pub GetRetrievalFilterStackSize: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
    pub AddMessage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_CATEGORY,
        D3D12_MESSAGE_SEVERITY,
        D3D12_MESSAGE_ID,
        windows_core::PCSTR,
    ) -> windows_core::HRESULT,
    pub AddApplicationMessage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_SEVERITY,
        windows_core::PCSTR,
    ) -> windows_core::HRESULT,
    pub SetBreakOnCategory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_CATEGORY,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub SetBreakOnSeverity: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_SEVERITY,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub SetBreakOnID: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_ID,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub GetBreakOnCategory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_CATEGORY,
    ) -> windows_core::BOOL,
    pub GetBreakOnSeverity: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        D3D12_MESSAGE_SEVERITY,
    ) -> windows_core::BOOL,
    pub GetBreakOnID:
        unsafe extern "system" fn(*mut core::ffi::c_void, D3D12_MESSAGE_ID) -> windows_core::BOOL,
    pub SetMuteDebugOutput: unsafe extern "system" fn(*mut core::ffi::c_void, windows_core::BOOL),
    pub GetMuteDebugOutput: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::BOOL,
}
windows_core::imp::define_interface!(
    ID3D12Object,
    ID3D12Object_Vtbl,
    0xc4fec28f_7966_4e95_9f94_f431cb56c3b8
);
windows_core::imp::interface_hierarchy!(ID3D12Object, windows_core::IUnknown);
impl ID3D12Object {
    pub unsafe fn GetPrivateData(
        &self,
        guid: *const windows_core::GUID,
        pdatasize: *mut UINT,
        pdata: Option<*mut core::ffi::c_void>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetPrivateData)(
                windows_core::Interface::as_raw(self),
                guid,
                pdatasize as _,
                pdata.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
    pub unsafe fn SetPrivateData(
        &self,
        guid: *const windows_core::GUID,
        datasize: UINT,
        pdata: Option<*const core::ffi::c_void>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetPrivateData)(
                windows_core::Interface::as_raw(self),
                guid,
                datasize,
                pdata.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
    pub unsafe fn SetPrivateDataInterface<P1>(
        &self,
        guid: *const windows_core::GUID,
        pdata: P1,
    ) -> windows_core::HRESULT
    where
        P1: windows_core::Param<windows_core::IUnknown>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPrivateDataInterface)(
                windows_core::Interface::as_raw(self),
                guid,
                pdata.param().abi(),
            )
        }
    }
    pub unsafe fn SetName<P0>(&self, name: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetName)(
                windows_core::Interface::as_raw(self),
                name.param().abi(),
            )
        }
    }
}
#[repr(C)]
pub struct ID3D12Object_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub GetPrivateData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut UINT,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPrivateData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        UINT,
        *const core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPrivateDataInterface: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    ID3D12Pageable,
    ID3D12Pageable_Vtbl,
    0x63ee58fb_1268_4835_86da_f008ce62f0d6
);
impl core::ops::Deref for ID3D12Pageable {
    type Target = ID3D12DeviceChild;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12Pageable,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild
);
#[repr(C)]
pub struct ID3D12Pageable_Vtbl {
    pub base__: ID3D12DeviceChild_Vtbl,
}
windows_core::imp::define_interface!(
    ID3D12PipelineState,
    ID3D12PipelineState_Vtbl,
    0x765a30f3_f624_4c6f_a828_ace948622445
);
impl core::ops::Deref for ID3D12PipelineState {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12PipelineState,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
impl ID3D12PipelineState {
    pub unsafe fn GetCachedBlob(&self) -> windows_core::Result<ID3D10Blob> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCachedBlob)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ID3D12PipelineState_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    pub GetCachedBlob: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    ID3D12QueryHeap,
    ID3D12QueryHeap_Vtbl,
    0x0d9658ae_ed45_469e_a61d_970ec583cab4
);
impl core::ops::Deref for ID3D12QueryHeap {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12QueryHeap,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
#[repr(C)]
pub struct ID3D12QueryHeap_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
}
windows_core::imp::define_interface!(
    ID3D12Resource,
    ID3D12Resource_Vtbl,
    0x696442be_a72e_4059_bc79_5b5c98040fad
);
impl core::ops::Deref for ID3D12Resource {
    type Target = ID3D12Pageable;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12Resource,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild,
    ID3D12Pageable
);
impl ID3D12Resource {
    pub unsafe fn Map(
        &self,
        subresource: UINT,
        preadrange: Option<*const D3D12_RANGE>,
        ppdata: Option<*mut *mut core::ffi::c_void>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Map)(
                windows_core::Interface::as_raw(self),
                subresource,
                preadrange.unwrap_or(core::mem::zeroed()) as _,
                ppdata.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
    pub unsafe fn Unmap(&self, subresource: UINT, pwrittenrange: Option<*const D3D12_RANGE>) {
        unsafe {
            (windows_core::Interface::vtable(self).Unmap)(
                windows_core::Interface::as_raw(self),
                subresource,
                pwrittenrange.unwrap_or(core::mem::zeroed()) as _,
            );
        }
    }
    pub unsafe fn GetDesc(&self) -> D3D12_RESOURCE_DESC {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDesc)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            );
            result__
        }
    }
    pub unsafe fn GetGPUVirtualAddress(&self) -> D3D12_GPU_VIRTUAL_ADDRESS {
        unsafe {
            (windows_core::Interface::vtable(self).GetGPUVirtualAddress)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn WriteToSubresource(
        &self,
        dstsubresource: UINT,
        pdstbox: Option<*const D3D12_BOX>,
        psrcdata: *const core::ffi::c_void,
        srcrowpitch: UINT,
        srcdepthpitch: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).WriteToSubresource)(
                windows_core::Interface::as_raw(self),
                dstsubresource,
                pdstbox.unwrap_or(core::mem::zeroed()) as _,
                psrcdata,
                srcrowpitch,
                srcdepthpitch,
            )
        }
    }
    pub unsafe fn ReadFromSubresource(
        &self,
        pdstdata: *mut core::ffi::c_void,
        dstrowpitch: UINT,
        dstdepthpitch: UINT,
        srcsubresource: UINT,
        psrcbox: Option<*const D3D12_BOX>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).ReadFromSubresource)(
                windows_core::Interface::as_raw(self),
                pdstdata as _,
                dstrowpitch,
                dstdepthpitch,
                srcsubresource,
                psrcbox.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
    pub unsafe fn GetHeapProperties(
        &self,
        pheapproperties: Option<*mut D3D12_HEAP_PROPERTIES>,
        pheapflags: Option<*mut D3D12_HEAP_FLAGS>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetHeapProperties)(
                windows_core::Interface::as_raw(self),
                pheapproperties.unwrap_or(core::mem::zeroed()) as _,
                pheapflags.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
}
#[repr(C)]
pub struct ID3D12Resource_Vtbl {
    pub base__: ID3D12Pageable_Vtbl,
    pub Map: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const D3D12_RANGE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Unmap: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const D3D12_RANGE),
    pub GetDesc: unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D12_RESOURCE_DESC),
    pub GetGPUVirtualAddress:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> D3D12_GPU_VIRTUAL_ADDRESS,
    pub WriteToSubresource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const D3D12_BOX,
        *const core::ffi::c_void,
        UINT,
        UINT,
    ) -> windows_core::HRESULT,
    pub ReadFromSubresource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        UINT,
        UINT,
        *const D3D12_BOX,
    ) -> windows_core::HRESULT,
    pub GetHeapProperties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut D3D12_HEAP_PROPERTIES,
        *mut D3D12_HEAP_FLAGS,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    ID3D12RootSignature,
    ID3D12RootSignature_Vtbl,
    0xc54a6b66_72df_4ee8_8be5_a946a1429214
);
impl core::ops::Deref for ID3D12RootSignature {
    type Target = ID3D12DeviceChild;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    ID3D12RootSignature,
    windows_core::IUnknown,
    ID3D12Object,
    ID3D12DeviceChild
);
#[repr(C)]
pub struct ID3D12RootSignature_Vtbl {
    pub base__: ID3D12DeviceChild_Vtbl,
}
pub type ID3DBlob = ID3D10Blob;
windows_core::imp::define_interface!(ID3DInclude, ID3DInclude_Vtbl);
#[repr(C)]
pub struct ID3DInclude_Vtbl {
    Open: usize,
    Close: usize,
}
pub const IDC_ARROW: windows_core::PCWSTR = windows_core::PCWSTR(32512 as _);
windows_core::imp::define_interface!(
    IDXGIAdapter,
    IDXGIAdapter_Vtbl,
    0x2411e7e1_12ac_4ccf_bd14_9798e8534dc0
);
impl core::ops::Deref for IDXGIAdapter {
    type Target = IDXGIObject;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IDXGIAdapter, windows_core::IUnknown, IDXGIObject);
impl IDXGIAdapter {
    pub unsafe fn EnumOutputs(&self, output: UINT) -> windows_core::Result<IDXGIOutput> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnumOutputs)(
                windows_core::Interface::as_raw(self),
                output,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetDesc(&self, pdesc: *mut DXGI_ADAPTER_DESC) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDesc)(
                windows_core::Interface::as_raw(self),
                pdesc as _,
            )
        }
    }
    pub unsafe fn CheckInterfaceSupport(
        &self,
        interfacename: *const windows_core::GUID,
        pumdversion: *mut LARGE_INTEGER,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CheckInterfaceSupport)(
                windows_core::Interface::as_raw(self),
                interfacename,
                pumdversion as _,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGIAdapter_Vtbl {
    pub base__: IDXGIObject_Vtbl,
    pub EnumOutputs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDesc: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_ADAPTER_DESC,
    ) -> windows_core::HRESULT,
    pub CheckInterfaceSupport: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut LARGE_INTEGER,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIAdapter1,
    IDXGIAdapter1_Vtbl,
    0x29038f61_3839_4626_91fd_086879011a05
);
impl core::ops::Deref for IDXGIAdapter1 {
    type Target = IDXGIAdapter;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIAdapter1,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIAdapter
);
impl IDXGIAdapter1 {
    pub unsafe fn GetDesc1(&self, pdesc: *mut DXGI_ADAPTER_DESC1) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDesc1)(
                windows_core::Interface::as_raw(self),
                pdesc as _,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGIAdapter1_Vtbl {
    pub base__: IDXGIAdapter_Vtbl,
    pub GetDesc1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_ADAPTER_DESC1,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIDeviceSubObject,
    IDXGIDeviceSubObject_Vtbl,
    0x3d3e0379_f9de_4d58_bb6c_18d62992f1a6
);
impl core::ops::Deref for IDXGIDeviceSubObject {
    type Target = IDXGIObject;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IDXGIDeviceSubObject, windows_core::IUnknown, IDXGIObject);
impl IDXGIDeviceSubObject {
    pub unsafe fn GetDevice<T>(&self) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).GetDevice)(
                windows_core::Interface::as_raw(self),
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDXGIDeviceSubObject_Vtbl {
    pub base__: IDXGIObject_Vtbl,
    pub GetDevice: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIFactory,
    IDXGIFactory_Vtbl,
    0x7b7166ec_21c7_44ae_b21a_c9ae321ae369
);
impl core::ops::Deref for IDXGIFactory {
    type Target = IDXGIObject;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IDXGIFactory, windows_core::IUnknown, IDXGIObject);
impl IDXGIFactory {
    pub unsafe fn EnumAdapters(&self, adapter: UINT) -> windows_core::Result<IDXGIAdapter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnumAdapters)(
                windows_core::Interface::as_raw(self),
                adapter,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn MakeWindowAssociation(
        &self,
        windowhandle: HWND,
        flags: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).MakeWindowAssociation)(
                windows_core::Interface::as_raw(self),
                windowhandle as _,
                flags,
            )
        }
    }
    pub unsafe fn GetWindowAssociation(&self, pwindowhandle: *mut HWND) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetWindowAssociation)(
                windows_core::Interface::as_raw(self),
                pwindowhandle as _,
            )
        }
    }
    pub unsafe fn CreateSwapChain<P0>(
        &self,
        pdevice: P0,
        pdesc: *const DXGI_SWAP_CHAIN_DESC,
    ) -> windows_core::Result<IDXGISwapChain>
    where
        P0: windows_core::Param<windows_core::IUnknown>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSwapChain)(
                windows_core::Interface::as_raw(self),
                pdevice.param().abi(),
                pdesc,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSoftwareAdapter(
        &self,
        module: HMODULE,
    ) -> windows_core::Result<IDXGIAdapter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSoftwareAdapter)(
                windows_core::Interface::as_raw(self),
                module,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory_Vtbl {
    pub base__: IDXGIObject_Vtbl,
    pub EnumAdapters: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MakeWindowAssociation:
        unsafe extern "system" fn(*mut core::ffi::c_void, HWND, UINT) -> windows_core::HRESULT,
    pub GetWindowAssociation:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut HWND) -> windows_core::HRESULT,
    pub CreateSwapChain: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const DXGI_SWAP_CHAIN_DESC,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSoftwareAdapter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HMODULE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIFactory1,
    IDXGIFactory1_Vtbl,
    0x770aae78_f26f_4dba_a829_253c83d1b387
);
impl core::ops::Deref for IDXGIFactory1 {
    type Target = IDXGIFactory;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIFactory1,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIFactory
);
impl IDXGIFactory1 {
    pub unsafe fn EnumAdapters1(&self, adapter: UINT) -> windows_core::Result<IDXGIAdapter1> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnumAdapters1)(
                windows_core::Interface::as_raw(self),
                adapter,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn IsCurrent(&self) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).IsCurrent)(windows_core::Interface::as_raw(self))
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory1_Vtbl {
    pub base__: IDXGIFactory_Vtbl,
    pub EnumAdapters1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsCurrent: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::BOOL,
}
windows_core::imp::define_interface!(
    IDXGIFactory2,
    IDXGIFactory2_Vtbl,
    0x50c83a1c_e072_4c48_87b0_3630fa36a6d0
);
impl core::ops::Deref for IDXGIFactory2 {
    type Target = IDXGIFactory1;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIFactory2,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIFactory,
    IDXGIFactory1
);
impl IDXGIFactory2 {
    pub unsafe fn IsWindowedStereoEnabled(&self) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).IsWindowedStereoEnabled)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn CreateSwapChainForHwnd<P0, P4>(
        &self,
        pdevice: P0,
        hwnd: HWND,
        pdesc: *const DXGI_SWAP_CHAIN_DESC1,
        pfullscreendesc: Option<*const DXGI_SWAP_CHAIN_FULLSCREEN_DESC>,
        prestricttooutput: P4,
    ) -> windows_core::Result<IDXGISwapChain1>
    where
        P0: windows_core::Param<windows_core::IUnknown>,
        P4: windows_core::Param<IDXGIOutput>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSwapChainForHwnd)(
                windows_core::Interface::as_raw(self),
                pdevice.param().abi(),
                hwnd,
                pdesc,
                pfullscreendesc.unwrap_or(core::mem::zeroed()) as _,
                prestricttooutput.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSwapChainForCoreWindow<P0, P1, P3>(
        &self,
        pdevice: P0,
        pwindow: P1,
        pdesc: *const DXGI_SWAP_CHAIN_DESC1,
        prestricttooutput: P3,
    ) -> windows_core::Result<IDXGISwapChain1>
    where
        P0: windows_core::Param<windows_core::IUnknown>,
        P1: windows_core::Param<windows_core::IUnknown>,
        P3: windows_core::Param<IDXGIOutput>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSwapChainForCoreWindow)(
                windows_core::Interface::as_raw(self),
                pdevice.param().abi(),
                pwindow.param().abi(),
                pdesc,
                prestricttooutput.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetSharedResourceAdapterLuid(
        &self,
        hresource: HANDLE,
        pluid: *mut LUID,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetSharedResourceAdapterLuid)(
                windows_core::Interface::as_raw(self),
                hresource,
                pluid as _,
            )
        }
    }
    pub unsafe fn RegisterStereoStatusWindow(
        &self,
        windowhandle: HWND,
        wmsg: UINT,
        pdwcookie: *mut DWORD,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).RegisterStereoStatusWindow)(
                windows_core::Interface::as_raw(self),
                windowhandle,
                wmsg,
                pdwcookie as _,
            )
        }
    }
    pub unsafe fn RegisterStereoStatusEvent(
        &self,
        hevent: HANDLE,
        pdwcookie: *mut DWORD,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).RegisterStereoStatusEvent)(
                windows_core::Interface::as_raw(self),
                hevent,
                pdwcookie as _,
            )
        }
    }
    pub unsafe fn UnregisterStereoStatus(&self, dwcookie: DWORD) {
        unsafe {
            (windows_core::Interface::vtable(self).UnregisterStereoStatus)(
                windows_core::Interface::as_raw(self),
                dwcookie,
            );
        }
    }
    pub unsafe fn RegisterOcclusionStatusWindow(
        &self,
        windowhandle: HWND,
        wmsg: UINT,
        pdwcookie: *mut DWORD,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).RegisterOcclusionStatusWindow)(
                windows_core::Interface::as_raw(self),
                windowhandle,
                wmsg,
                pdwcookie as _,
            )
        }
    }
    pub unsafe fn RegisterOcclusionStatusEvent(
        &self,
        hevent: HANDLE,
        pdwcookie: *mut DWORD,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).RegisterOcclusionStatusEvent)(
                windows_core::Interface::as_raw(self),
                hevent,
                pdwcookie as _,
            )
        }
    }
    pub unsafe fn UnregisterOcclusionStatus(&self, dwcookie: DWORD) {
        unsafe {
            (windows_core::Interface::vtable(self).UnregisterOcclusionStatus)(
                windows_core::Interface::as_raw(self),
                dwcookie,
            );
        }
    }
    pub unsafe fn CreateSwapChainForComposition<P0, P2>(
        &self,
        pdevice: P0,
        pdesc: *const DXGI_SWAP_CHAIN_DESC1,
        prestricttooutput: P2,
    ) -> windows_core::Result<IDXGISwapChain1>
    where
        P0: windows_core::Param<windows_core::IUnknown>,
        P2: windows_core::Param<IDXGIOutput>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSwapChainForComposition)(
                windows_core::Interface::as_raw(self),
                pdevice.param().abi(),
                pdesc,
                prestricttooutput.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory2_Vtbl {
    pub base__: IDXGIFactory1_Vtbl,
    pub IsWindowedStereoEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::BOOL,
    pub CreateSwapChainForHwnd: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        HWND,
        *const DXGI_SWAP_CHAIN_DESC1,
        *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSwapChainForCoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const DXGI_SWAP_CHAIN_DESC1,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetSharedResourceAdapterLuid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HANDLE,
        *mut LUID,
    ) -> windows_core::HRESULT,
    pub RegisterStereoStatusWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HWND,
        UINT,
        *mut DWORD,
    ) -> windows_core::HRESULT,
    pub RegisterStereoStatusEvent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HANDLE,
        *mut DWORD,
    ) -> windows_core::HRESULT,
    pub UnregisterStereoStatus: unsafe extern "system" fn(*mut core::ffi::c_void, DWORD),
    pub RegisterOcclusionStatusWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HWND,
        UINT,
        *mut DWORD,
    ) -> windows_core::HRESULT,
    pub RegisterOcclusionStatusEvent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HANDLE,
        *mut DWORD,
    ) -> windows_core::HRESULT,
    pub UnregisterOcclusionStatus: unsafe extern "system" fn(*mut core::ffi::c_void, DWORD),
    pub CreateSwapChainForComposition: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const DXGI_SWAP_CHAIN_DESC1,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIFactory3,
    IDXGIFactory3_Vtbl,
    0x25483823_cd46_4c7d_86ca_47aa95b837bd
);
impl core::ops::Deref for IDXGIFactory3 {
    type Target = IDXGIFactory2;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIFactory3,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIFactory,
    IDXGIFactory1,
    IDXGIFactory2
);
impl IDXGIFactory3 {
    pub unsafe fn GetCreationFlags(&self) -> UINT {
        unsafe {
            (windows_core::Interface::vtable(self).GetCreationFlags)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory3_Vtbl {
    pub base__: IDXGIFactory2_Vtbl,
    pub GetCreationFlags: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
}
windows_core::imp::define_interface!(
    IDXGIFactory4,
    IDXGIFactory4_Vtbl,
    0x1bc6ea02_ef36_464f_bf0c_21ca39e5168a
);
impl core::ops::Deref for IDXGIFactory4 {
    type Target = IDXGIFactory3;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIFactory4,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIFactory,
    IDXGIFactory1,
    IDXGIFactory2,
    IDXGIFactory3
);
impl IDXGIFactory4 {
    pub unsafe fn EnumAdapterByLuid<T>(&self, adapterluid: LUID) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).EnumAdapterByLuid)(
                windows_core::Interface::as_raw(self),
                adapterluid,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn EnumWarpAdapter<T>(&self) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).EnumWarpAdapter)(
                windows_core::Interface::as_raw(self),
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory4_Vtbl {
    pub base__: IDXGIFactory3_Vtbl,
    pub EnumAdapterByLuid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        LUID,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EnumWarpAdapter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIFactory5,
    IDXGIFactory5_Vtbl,
    0x7632e1f5_ee65_4dca_87fd_84cd75f8838d
);
impl core::ops::Deref for IDXGIFactory5 {
    type Target = IDXGIFactory4;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIFactory5,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIFactory,
    IDXGIFactory1,
    IDXGIFactory2,
    IDXGIFactory3,
    IDXGIFactory4
);
impl IDXGIFactory5 {
    pub unsafe fn CheckFeatureSupport(
        &self,
        feature: DXGI_FEATURE,
        pfeaturesupportdata: *mut core::ffi::c_void,
        featuresupportdatasize: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CheckFeatureSupport)(
                windows_core::Interface::as_raw(self),
                feature,
                pfeaturesupportdata as _,
                featuresupportdatasize,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory5_Vtbl {
    pub base__: IDXGIFactory4_Vtbl,
    pub CheckFeatureSupport: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DXGI_FEATURE,
        *mut core::ffi::c_void,
        UINT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIFactory6,
    IDXGIFactory6_Vtbl,
    0xc1b6694f_ff09_44a9_b03c_77900a0a1d17
);
impl core::ops::Deref for IDXGIFactory6 {
    type Target = IDXGIFactory5;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGIFactory6,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIFactory,
    IDXGIFactory1,
    IDXGIFactory2,
    IDXGIFactory3,
    IDXGIFactory4,
    IDXGIFactory5
);
impl IDXGIFactory6 {
    pub unsafe fn EnumAdapterByGpuPreference<T>(
        &self,
        adapter: UINT,
        gpupreference: DXGI_GPU_PREFERENCE,
    ) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).EnumAdapterByGpuPreference)(
                windows_core::Interface::as_raw(self),
                adapter,
                gpupreference,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDXGIFactory6_Vtbl {
    pub base__: IDXGIFactory5_Vtbl,
    pub EnumAdapterByGpuPreference: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        DXGI_GPU_PREFERENCE,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIObject,
    IDXGIObject_Vtbl,
    0xaec22fb8_76f3_4639_9be0_28eb43a67a2e
);
windows_core::imp::interface_hierarchy!(IDXGIObject, windows_core::IUnknown);
impl IDXGIObject {
    pub unsafe fn SetPrivateData(
        &self,
        name: *const windows_core::GUID,
        datasize: UINT,
        pdata: *const core::ffi::c_void,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetPrivateData)(
                windows_core::Interface::as_raw(self),
                name,
                datasize,
                pdata,
            )
        }
    }
    pub unsafe fn SetPrivateDataInterface<P1>(
        &self,
        name: *const windows_core::GUID,
        punknown: P1,
    ) -> windows_core::HRESULT
    where
        P1: windows_core::Param<windows_core::IUnknown>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPrivateDataInterface)(
                windows_core::Interface::as_raw(self),
                name,
                punknown.param().abi(),
            )
        }
    }
    pub unsafe fn GetPrivateData(
        &self,
        name: *const windows_core::GUID,
        pdatasize: *mut UINT,
        pdata: *mut core::ffi::c_void,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetPrivateData)(
                windows_core::Interface::as_raw(self),
                name,
                pdatasize as _,
                pdata as _,
            )
        }
    }
    pub unsafe fn GetParent<T>(&self) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).GetParent)(
                windows_core::Interface::as_raw(self),
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDXGIObject_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub SetPrivateData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        UINT,
        *const core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPrivateDataInterface: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetPrivateData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut UINT,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetParent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGIOutput,
    IDXGIOutput_Vtbl,
    0xae02eedb_c735_4690_8d52_5a8dc20213aa
);
impl core::ops::Deref for IDXGIOutput {
    type Target = IDXGIObject;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IDXGIOutput, windows_core::IUnknown, IDXGIObject);
#[repr(C)]
pub struct IDXGIOutput_Vtbl {
    pub base__: IDXGIObject_Vtbl,
    GetDesc: usize,
    GetDisplayModeList: usize,
    FindClosestMatchingMode: usize,
    WaitForVBlank: usize,
    TakeOwnership: usize,
    ReleaseOwnership: usize,
    GetGammaControlCapabilities: usize,
    SetGammaControl: usize,
    GetGammaControl: usize,
    SetDisplaySurface: usize,
    GetDisplaySurfaceData: usize,
    GetFrameStatistics: usize,
}
windows_core::imp::define_interface!(
    IDXGISwapChain,
    IDXGISwapChain_Vtbl,
    0x310d36a0_d2e7_4c0a_aa04_6a9d23b8886a
);
impl core::ops::Deref for IDXGISwapChain {
    type Target = IDXGIDeviceSubObject;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGISwapChain,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIDeviceSubObject
);
impl IDXGISwapChain {
    pub unsafe fn Present(&self, syncinterval: UINT, flags: UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Present)(
                windows_core::Interface::as_raw(self),
                syncinterval,
                flags,
            )
        }
    }
    pub unsafe fn GetBuffer<T>(&self, buffer: UINT) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).GetBuffer)(
                windows_core::Interface::as_raw(self),
                buffer,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn SetFullscreenState<P1>(
        &self,
        fullscreen: bool,
        ptarget: P1,
    ) -> windows_core::HRESULT
    where
        P1: windows_core::Param<IDXGIOutput>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetFullscreenState)(
                windows_core::Interface::as_raw(self),
                fullscreen.into(),
                ptarget.param().abi(),
            )
        }
    }
    pub unsafe fn GetFullscreenState(
        &self,
        pfullscreen: Option<*mut windows_core::BOOL>,
        pptarget: Option<*mut Option<IDXGIOutput>>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetFullscreenState)(
                windows_core::Interface::as_raw(self),
                pfullscreen.unwrap_or(core::mem::zeroed()) as _,
                pptarget.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
    pub unsafe fn GetDesc(&self, pdesc: *mut DXGI_SWAP_CHAIN_DESC) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDesc)(
                windows_core::Interface::as_raw(self),
                pdesc as _,
            )
        }
    }
    pub unsafe fn ResizeBuffers(
        &self,
        buffercount: UINT,
        width: UINT,
        height: UINT,
        newformat: DXGI_FORMAT,
        swapchainflags: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).ResizeBuffers)(
                windows_core::Interface::as_raw(self),
                buffercount,
                width,
                height,
                newformat,
                swapchainflags,
            )
        }
    }
    pub unsafe fn ResizeTarget(
        &self,
        pnewtargetparameters: *const DXGI_MODE_DESC,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).ResizeTarget)(
                windows_core::Interface::as_raw(self),
                pnewtargetparameters,
            )
        }
    }
    pub unsafe fn GetContainingOutput(&self) -> windows_core::Result<IDXGIOutput> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetContainingOutput)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetFrameStatistics(
        &self,
        pstats: *mut DXGI_FRAME_STATISTICS,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetFrameStatistics)(
                windows_core::Interface::as_raw(self),
                pstats as _,
            )
        }
    }
    pub unsafe fn GetLastPresentCount(
        &self,
        plastpresentcount: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetLastPresentCount)(
                windows_core::Interface::as_raw(self),
                plastpresentcount as _,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGISwapChain_Vtbl {
    pub base__: IDXGIDeviceSubObject_Vtbl,
    pub Present:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT) -> windows_core::HRESULT,
    pub GetBuffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetFullscreenState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::BOOL,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFullscreenState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::BOOL,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDesc: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_SWAP_CHAIN_DESC,
    ) -> windows_core::HRESULT,
    pub ResizeBuffers: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        UINT,
        DXGI_FORMAT,
        UINT,
    ) -> windows_core::HRESULT,
    pub ResizeTarget: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const DXGI_MODE_DESC,
    ) -> windows_core::HRESULT,
    pub GetContainingOutput: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFrameStatistics: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_FRAME_STATISTICS,
    ) -> windows_core::HRESULT,
    pub GetLastPresentCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGISwapChain1,
    IDXGISwapChain1_Vtbl,
    0x790a45f7_0d42_4876_983a_0a55cfe6f4aa
);
impl core::ops::Deref for IDXGISwapChain1 {
    type Target = IDXGISwapChain;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGISwapChain1,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIDeviceSubObject,
    IDXGISwapChain
);
impl IDXGISwapChain1 {
    pub unsafe fn GetDesc1(&self, pdesc: *mut DXGI_SWAP_CHAIN_DESC1) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDesc1)(
                windows_core::Interface::as_raw(self),
                pdesc as _,
            )
        }
    }
    pub unsafe fn GetFullscreenDesc(
        &self,
        pdesc: *mut DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetFullscreenDesc)(
                windows_core::Interface::as_raw(self),
                pdesc as _,
            )
        }
    }
    pub unsafe fn GetHwnd(&self, phwnd: *mut HWND) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetHwnd)(
                windows_core::Interface::as_raw(self),
                phwnd as _,
            )
        }
    }
    pub unsafe fn GetCoreWindow<T>(&self) -> windows_core::Result<T>
    where
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).GetCoreWindow)(
                windows_core::Interface::as_raw(self),
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn Present1(
        &self,
        syncinterval: UINT,
        presentflags: UINT,
        ppresentparameters: *const DXGI_PRESENT_PARAMETERS,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Present1)(
                windows_core::Interface::as_raw(self),
                syncinterval,
                presentflags,
                ppresentparameters,
            )
        }
    }
    pub unsafe fn IsTemporaryMonoSupported(&self) -> windows_core::BOOL {
        unsafe {
            (windows_core::Interface::vtable(self).IsTemporaryMonoSupported)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetRestrictToOutput(
        &self,
        pprestricttooutput: *mut Option<IDXGIOutput>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetRestrictToOutput)(
                windows_core::Interface::as_raw(self),
                pprestricttooutput as _,
            )
        }
    }
    pub unsafe fn SetBackgroundColor(&self, pcolor: *const DXGI_RGBA) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBackgroundColor)(
                windows_core::Interface::as_raw(self),
                pcolor,
            )
        }
    }
    pub unsafe fn GetBackgroundColor(&self, pcolor: *mut DXGI_RGBA) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetBackgroundColor)(
                windows_core::Interface::as_raw(self),
                pcolor as _,
            )
        }
    }
    pub unsafe fn SetRotation(&self, rotation: DXGI_MODE_ROTATION) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetRotation)(
                windows_core::Interface::as_raw(self),
                rotation,
            )
        }
    }
    pub unsafe fn GetRotation(&self, protation: *mut DXGI_MODE_ROTATION) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetRotation)(
                windows_core::Interface::as_raw(self),
                protation as _,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGISwapChain1_Vtbl {
    pub base__: IDXGISwapChain_Vtbl,
    pub GetDesc1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_SWAP_CHAIN_DESC1,
    ) -> windows_core::HRESULT,
    pub GetFullscreenDesc: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
    ) -> windows_core::HRESULT,
    pub GetHwnd:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut HWND) -> windows_core::HRESULT,
    pub GetCoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Present1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const DXGI_PRESENT_PARAMETERS,
    ) -> windows_core::HRESULT,
    pub IsTemporaryMonoSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::BOOL,
    pub GetRestrictToOutput: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBackgroundColor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const DXGI_RGBA,
    ) -> windows_core::HRESULT,
    pub GetBackgroundColor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_RGBA) -> windows_core::HRESULT,
    pub SetRotation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DXGI_MODE_ROTATION,
    ) -> windows_core::HRESULT,
    pub GetRotation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_MODE_ROTATION,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGISwapChain2,
    IDXGISwapChain2_Vtbl,
    0xa8be2ac4_199f_4946_b331_79599fb98de7
);
impl core::ops::Deref for IDXGISwapChain2 {
    type Target = IDXGISwapChain1;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGISwapChain2,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIDeviceSubObject,
    IDXGISwapChain,
    IDXGISwapChain1
);
impl IDXGISwapChain2 {
    pub unsafe fn SetSourceSize(&self, width: UINT, height: UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetSourceSize)(
                windows_core::Interface::as_raw(self),
                width,
                height,
            )
        }
    }
    pub unsafe fn GetSourceSize(
        &self,
        pwidth: *mut UINT,
        pheight: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetSourceSize)(
                windows_core::Interface::as_raw(self),
                pwidth as _,
                pheight as _,
            )
        }
    }
    pub unsafe fn SetMaximumFrameLatency(&self, maxlatency: UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetMaximumFrameLatency)(
                windows_core::Interface::as_raw(self),
                maxlatency,
            )
        }
    }
    pub unsafe fn GetMaximumFrameLatency(&self, pmaxlatency: *mut UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetMaximumFrameLatency)(
                windows_core::Interface::as_raw(self),
                pmaxlatency as _,
            )
        }
    }
    pub unsafe fn GetFrameLatencyWaitableObject(&self) -> HANDLE {
        unsafe {
            (windows_core::Interface::vtable(self).GetFrameLatencyWaitableObject)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn SetMatrixTransform(
        &self,
        pmatrix: *const DXGI_MATRIX_3X2_F,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetMatrixTransform)(
                windows_core::Interface::as_raw(self),
                pmatrix,
            )
        }
    }
    pub unsafe fn GetMatrixTransform(
        &self,
        pmatrix: *mut DXGI_MATRIX_3X2_F,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetMatrixTransform)(
                windows_core::Interface::as_raw(self),
                pmatrix as _,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGISwapChain2_Vtbl {
    pub base__: IDXGISwapChain1_Vtbl,
    pub SetSourceSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT) -> windows_core::HRESULT,
    pub GetSourceSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut UINT,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub SetMaximumFrameLatency:
        unsafe extern "system" fn(*mut core::ffi::c_void, UINT) -> windows_core::HRESULT,
    pub GetMaximumFrameLatency:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
    pub GetFrameLatencyWaitableObject: unsafe extern "system" fn(*mut core::ffi::c_void) -> HANDLE,
    pub SetMatrixTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const DXGI_MATRIX_3X2_F,
    ) -> windows_core::HRESULT,
    pub GetMatrixTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DXGI_MATRIX_3X2_F,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDXGISwapChain3,
    IDXGISwapChain3_Vtbl,
    0x94d99bdb_f1f8_4ab0_b236_7da0170edab1
);
impl core::ops::Deref for IDXGISwapChain3 {
    type Target = IDXGISwapChain2;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDXGISwapChain3,
    windows_core::IUnknown,
    IDXGIObject,
    IDXGIDeviceSubObject,
    IDXGISwapChain,
    IDXGISwapChain1,
    IDXGISwapChain2
);
impl IDXGISwapChain3 {
    pub unsafe fn GetCurrentBackBufferIndex(&self) -> UINT {
        unsafe {
            (windows_core::Interface::vtable(self).GetCurrentBackBufferIndex)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn CheckColorSpaceSupport(
        &self,
        colorspace: DXGI_COLOR_SPACE_TYPE,
        pcolorspacesupport: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CheckColorSpaceSupport)(
                windows_core::Interface::as_raw(self),
                colorspace,
                pcolorspacesupport as _,
            )
        }
    }
    pub unsafe fn SetColorSpace1(
        &self,
        colorspace: DXGI_COLOR_SPACE_TYPE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetColorSpace1)(
                windows_core::Interface::as_raw(self),
                colorspace,
            )
        }
    }
    pub unsafe fn ResizeBuffers1(
        &self,
        buffercount: UINT,
        width: UINT,
        height: UINT,
        format: DXGI_FORMAT,
        swapchainflags: UINT,
        pcreationnodemask: *const UINT,
        pppresentqueue: *const Option<windows_core::IUnknown>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).ResizeBuffers1)(
                windows_core::Interface::as_raw(self),
                buffercount,
                width,
                height,
                format,
                swapchainflags,
                pcreationnodemask,
                pppresentqueue as _,
            )
        }
    }
}
#[repr(C)]
pub struct IDXGISwapChain3_Vtbl {
    pub base__: IDXGISwapChain2_Vtbl,
    pub GetCurrentBackBufferIndex: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
    pub CheckColorSpaceSupport: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DXGI_COLOR_SPACE_TYPE,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub SetColorSpace1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DXGI_COLOR_SPACE_TYPE,
    ) -> windows_core::HRESULT,
    pub ResizeBuffers1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        UINT,
        DXGI_FORMAT,
        UINT,
        *const UINT,
        *const *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IEnumUnknown,
    IEnumUnknown_Vtbl,
    0x00000100_0000_0000_c000_000000000046
);
windows_core::imp::interface_hierarchy!(IEnumUnknown, windows_core::IUnknown);
#[repr(C)]
pub struct IEnumUnknown_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Next: usize,
    Skip: usize,
    Reset: usize,
    Clone: usize,
}
pub type IID = windows_core::GUID;
pub const INFINITE: u32 = 4294967295;
pub type INT = i32;
windows_core::imp::define_interface!(
    ISequentialStream,
    ISequentialStream_Vtbl,
    0x0c733a30_2a1c_11ce_ade5_00aa0044773d
);
windows_core::imp::interface_hierarchy!(ISequentialStream, windows_core::IUnknown);
#[repr(C)]
pub struct ISequentialStream_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Read: usize,
    Write: usize,
}
windows_core::imp::define_interface!(
    IStream,
    IStream_Vtbl,
    0x0000000c_0000_0000_c000_000000000046
);
impl core::ops::Deref for IStream {
    type Target = ISequentialStream;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IStream, windows_core::IUnknown, ISequentialStream);
#[repr(C)]
pub struct IStream_Vtbl {
    pub base__: ISequentialStream_Vtbl,
    Seek: usize,
    SetSize: usize,
    CopyTo: usize,
    Commit: usize,
    Revert: usize,
    LockRegion: usize,
    UnlockRegion: usize,
    Stat: usize,
    Clone: usize,
}
windows_core::imp::define_interface!(
    IWICBitmap,
    IWICBitmap_Vtbl,
    0x00000121_a8f2_4877_ba0a_fd2b6645fb94
);
impl core::ops::Deref for IWICBitmap {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IWICBitmap, windows_core::IUnknown, IWICBitmapSource);
#[repr(C)]
pub struct IWICBitmap_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Lock: usize,
    SetPalette: usize,
    SetResolution: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapClipper,
    IWICBitmapClipper_Vtbl,
    0xe4fbcf03_223d_4e81_9333_d635556dd1b5
);
impl core::ops::Deref for IWICBitmapClipper {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapClipper,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICBitmapClipper_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapCodecInfo,
    IWICBitmapCodecInfo_Vtbl,
    0xe87a44c4_b76e_4c47_8b09_298eb12a2714
);
impl core::ops::Deref for IWICBitmapCodecInfo {
    type Target = IWICComponentInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapCodecInfo,
    windows_core::IUnknown,
    IWICComponentInfo
);
#[repr(C)]
pub struct IWICBitmapCodecInfo_Vtbl {
    pub base__: IWICComponentInfo_Vtbl,
    GetContainerFormat: usize,
    GetPixelFormats: usize,
    GetColorManagementVersion: usize,
    GetDeviceManufacturer: usize,
    GetDeviceModels: usize,
    GetMimeTypes: usize,
    GetFileExtensions: usize,
    DoesSupportAnimation: usize,
    DoesSupportChromakey: usize,
    DoesSupportLossless: usize,
    DoesSupportMultiframe: usize,
    MatchesMimeType: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapDecoder,
    IWICBitmapDecoder_Vtbl,
    0x9edde9e7_8dee_47ea_99df_e6faf2ed44bf
);
windows_core::imp::interface_hierarchy!(IWICBitmapDecoder, windows_core::IUnknown);
impl IWICBitmapDecoder {
    pub unsafe fn QueryCapability<P0>(
        &self,
        pistream: P0,
        pdwcapability: *mut DWORD,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).QueryCapability)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                pdwcapability as _,
            )
        }
    }
    pub unsafe fn Initialize<P0>(
        &self,
        pistream: P0,
        cacheoptions: WICDecodeOptions,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                cacheoptions,
            )
        }
    }
    pub unsafe fn GetContainerFormat(
        &self,
        pguidcontainerformat: *mut windows_core::GUID,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetContainerFormat)(
                windows_core::Interface::as_raw(self),
                pguidcontainerformat as _,
            )
        }
    }
    pub unsafe fn GetDecoderInfo(&self) -> windows_core::Result<IWICBitmapDecoderInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDecoderInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CopyPalette<P0>(&self, pipalette: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICPalette>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyPalette)(
                windows_core::Interface::as_raw(self),
                pipalette.param().abi(),
            )
        }
    }
    pub unsafe fn GetMetadataQueryReader(&self) -> windows_core::Result<IWICMetadataQueryReader> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetMetadataQueryReader)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetPreview(&self) -> windows_core::Result<IWICBitmapSource> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPreview)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetColorContexts(
        &self,
        ccount: UINT,
        ppicolorcontexts: Option<*mut Option<IWICColorContext>>,
        pcactualcount: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetColorContexts)(
                windows_core::Interface::as_raw(self),
                ccount,
                ppicolorcontexts.unwrap_or(core::mem::zeroed()) as _,
                pcactualcount as _,
            )
        }
    }
    pub unsafe fn GetThumbnail(&self) -> windows_core::Result<IWICBitmapSource> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetThumbnail)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetFrameCount(&self, pcount: *mut UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetFrameCount)(
                windows_core::Interface::as_raw(self),
                pcount as _,
            )
        }
    }
    pub unsafe fn GetFrame(&self, index: UINT) -> windows_core::Result<IWICBitmapFrameDecode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFrame)(
                windows_core::Interface::as_raw(self),
                index,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IWICBitmapDecoder_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub QueryCapability: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DWORD,
    ) -> windows_core::HRESULT,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        WICDecodeOptions,
    ) -> windows_core::HRESULT,
    pub GetContainerFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
    pub GetDecoderInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CopyPalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetMetadataQueryReader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetPreview: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetColorContexts: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub GetThumbnail: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFrameCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
    pub GetFrame: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICBitmapDecoderInfo,
    IWICBitmapDecoderInfo_Vtbl,
    0xd8cd007f_d08f_4191_9bfc_236ea7f0e4b5
);
impl core::ops::Deref for IWICBitmapDecoderInfo {
    type Target = IWICBitmapCodecInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapDecoderInfo,
    windows_core::IUnknown,
    IWICComponentInfo,
    IWICBitmapCodecInfo
);
#[repr(C)]
pub struct IWICBitmapDecoderInfo_Vtbl {
    pub base__: IWICBitmapCodecInfo_Vtbl,
    GetPatterns: usize,
    MatchesPattern: usize,
    CreateInstance: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapEncoder,
    IWICBitmapEncoder_Vtbl,
    0x00000103_a8f2_4877_ba0a_fd2b6645fb94
);
windows_core::imp::interface_hierarchy!(IWICBitmapEncoder, windows_core::IUnknown);
#[repr(C)]
pub struct IWICBitmapEncoder_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Initialize: usize,
    GetContainerFormat: usize,
    GetEncoderInfo: usize,
    SetColorContexts: usize,
    SetPalette: usize,
    SetThumbnail: usize,
    SetPreview: usize,
    CreateNewFrame: usize,
    Commit: usize,
    GetMetadataQueryWriter: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapFlipRotator,
    IWICBitmapFlipRotator_Vtbl,
    0x5009834f_2d6a_41ce_9e1b_17c5aff7a782
);
impl core::ops::Deref for IWICBitmapFlipRotator {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapFlipRotator,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICBitmapFlipRotator_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapFrameDecode,
    IWICBitmapFrameDecode_Vtbl,
    0x3b16811b_6a43_4ec9_a813_3d930c13b940
);
impl core::ops::Deref for IWICBitmapFrameDecode {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapFrameDecode,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICBitmapFrameDecode_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    GetMetadataQueryReader: usize,
    GetColorContexts: usize,
    GetThumbnail: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapScaler,
    IWICBitmapScaler_Vtbl,
    0x00000302_a8f2_4877_ba0a_fd2b6645fb94
);
impl core::ops::Deref for IWICBitmapScaler {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IWICBitmapScaler, windows_core::IUnknown, IWICBitmapSource);
#[repr(C)]
pub struct IWICBitmapScaler_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapSource,
    IWICBitmapSource_Vtbl,
    0x00000120_a8f2_4877_ba0a_fd2b6645fb94
);
windows_core::imp::interface_hierarchy!(IWICBitmapSource, windows_core::IUnknown);
impl IWICBitmapSource {
    pub unsafe fn GetSize(
        &self,
        puiwidth: *mut UINT,
        puiheight: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetSize)(
                windows_core::Interface::as_raw(self),
                puiwidth as _,
                puiheight as _,
            )
        }
    }
    pub unsafe fn GetPixelFormat(
        &self,
        ppixelformat: *mut WICPixelFormatGUID,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetPixelFormat)(
                windows_core::Interface::as_raw(self),
                ppixelformat as _,
            )
        }
    }
    pub unsafe fn GetResolution(&self, pdpix: *mut f64, pdpiy: *mut f64) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetResolution)(
                windows_core::Interface::as_raw(self),
                pdpix as _,
                pdpiy as _,
            )
        }
    }
    pub unsafe fn CopyPalette<P0>(&self, pipalette: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICPalette>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyPalette)(
                windows_core::Interface::as_raw(self),
                pipalette.param().abi(),
            )
        }
    }
    pub unsafe fn CopyPixels(
        &self,
        prc: Option<*const WICRect>,
        cbstride: UINT,
        cbbuffersize: UINT,
        pbbuffer: *mut BYTE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CopyPixels)(
                windows_core::Interface::as_raw(self),
                prc.unwrap_or(core::mem::zeroed()) as _,
                cbstride,
                cbbuffersize,
                pbbuffer as _,
            )
        }
    }
}
#[repr(C)]
pub struct IWICBitmapSource_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub GetSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut UINT,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub GetPixelFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WICPixelFormatGUID,
    ) -> windows_core::HRESULT,
    pub GetResolution: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut f64,
        *mut f64,
    ) -> windows_core::HRESULT,
    pub CopyPalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CopyPixels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const WICRect,
        UINT,
        UINT,
        *mut BYTE,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICColorContext,
    IWICColorContext_Vtbl,
    0x3c613a02_34b2_44ea_9a7c_45aea9c6fd6d
);
windows_core::imp::interface_hierarchy!(IWICColorContext, windows_core::IUnknown);
#[repr(C)]
pub struct IWICColorContext_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    InitializeFromFilename: usize,
    InitializeFromMemory: usize,
    InitializeFromExifColorSpace: usize,
    GetType: usize,
    GetProfileBytes: usize,
    GetExifColorSpace: usize,
}
windows_core::imp::define_interface!(
    IWICColorTransform,
    IWICColorTransform_Vtbl,
    0xb66f034f_d0e2_40ab_b436_6de39e321a94
);
impl core::ops::Deref for IWICColorTransform {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICColorTransform,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICColorTransform_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICComponentInfo,
    IWICComponentInfo_Vtbl,
    0x23bc3f0a_698b_4357_886b_f24d50671334
);
windows_core::imp::interface_hierarchy!(IWICComponentInfo, windows_core::IUnknown);
#[repr(C)]
pub struct IWICComponentInfo_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    GetComponentType: usize,
    GetCLSID: usize,
    GetSigningStatus: usize,
    GetAuthor: usize,
    GetVendorGUID: usize,
    GetVersion: usize,
    GetSpecVersion: usize,
    GetFriendlyName: usize,
}
windows_core::imp::define_interface!(
    IWICFastMetadataEncoder,
    IWICFastMetadataEncoder_Vtbl,
    0xb84e2c09_78c9_4ac4_8bd3_524ae1663a2f
);
windows_core::imp::interface_hierarchy!(IWICFastMetadataEncoder, windows_core::IUnknown);
#[repr(C)]
pub struct IWICFastMetadataEncoder_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Commit: usize,
    GetMetadataQueryWriter: usize,
}
windows_core::imp::define_interface!(
    IWICFormatConverter,
    IWICFormatConverter_Vtbl,
    0x00000301_a8f2_4877_ba0a_fd2b6645fb94
);
impl core::ops::Deref for IWICFormatConverter {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICFormatConverter,
    windows_core::IUnknown,
    IWICBitmapSource
);
impl IWICFormatConverter {
    pub unsafe fn Initialize<P0, P3>(
        &self,
        pisource: P0,
        dstformat: *const windows_core::GUID,
        dither: WICBitmapDitherType,
        pipalette: P3,
        alphathresholdpercent: f64,
        palettetranslate: WICBitmapPaletteType,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICBitmapSource>,
        P3: windows_core::Param<IWICPalette>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                pisource.param().abi(),
                dstformat,
                dither,
                pipalette.param().abi(),
                alphathresholdpercent,
                palettetranslate,
            )
        }
    }
    pub unsafe fn CanConvert(
        &self,
        srcpixelformat: *const windows_core::GUID,
        dstpixelformat: *const windows_core::GUID,
        pfcanconvert: *mut windows_core::BOOL,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CanConvert)(
                windows_core::Interface::as_raw(self),
                srcpixelformat,
                dstpixelformat,
                pfcanconvert as _,
            )
        }
    }
}
#[repr(C)]
pub struct IWICFormatConverter_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        WICBitmapDitherType,
        *mut core::ffi::c_void,
        f64,
        WICBitmapPaletteType,
    ) -> windows_core::HRESULT,
    pub CanConvert: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut windows_core::BOOL,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICImagingFactory,
    IWICImagingFactory_Vtbl,
    0xec5ec8a9_c395_4314_9c77_54d7a935ff70
);
windows_core::imp::interface_hierarchy!(IWICImagingFactory, windows_core::IUnknown);
impl IWICImagingFactory {
    pub unsafe fn CreateDecoderFromFilename<P0>(
        &self,
        wzfilename: P0,
        pguidvendor: Option<*const windows_core::GUID>,
        dwdesiredaccess: DWORD,
        metadataoptions: WICDecodeOptions,
    ) -> windows_core::Result<IWICBitmapDecoder>
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoderFromFilename)(
                windows_core::Interface::as_raw(self),
                wzfilename.param().abi(),
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                dwdesiredaccess,
                metadataoptions,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateDecoderFromStream<P0>(
        &self,
        pistream: P0,
        pguidvendor: Option<*const windows_core::GUID>,
        metadataoptions: WICDecodeOptions,
    ) -> windows_core::Result<IWICBitmapDecoder>
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoderFromStream)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                metadataoptions,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateDecoderFromFileHandle(
        &self,
        hfile: ULONG_PTR,
        pguidvendor: Option<*const windows_core::GUID>,
        metadataoptions: WICDecodeOptions,
    ) -> windows_core::Result<IWICBitmapDecoder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoderFromFileHandle)(
                windows_core::Interface::as_raw(self),
                hfile,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                metadataoptions,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateComponentInfo(
        &self,
        clsidcomponent: *const IID,
    ) -> windows_core::Result<IWICComponentInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateComponentInfo)(
                windows_core::Interface::as_raw(self),
                clsidcomponent,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateDecoder(
        &self,
        guidcontainerformat: *const windows_core::GUID,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICBitmapDecoder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoder)(
                windows_core::Interface::as_raw(self),
                guidcontainerformat,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateEncoder(
        &self,
        guidcontainerformat: *const windows_core::GUID,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICBitmapEncoder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateEncoder)(
                windows_core::Interface::as_raw(self),
                guidcontainerformat,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreatePalette(&self) -> windows_core::Result<IWICPalette> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreatePalette)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateFormatConverter(&self) -> windows_core::Result<IWICFormatConverter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFormatConverter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapScaler(&self) -> windows_core::Result<IWICBitmapScaler> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapScaler)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapClipper(&self) -> windows_core::Result<IWICBitmapClipper> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapClipper)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFlipRotator(&self) -> windows_core::Result<IWICBitmapFlipRotator> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFlipRotator)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateStream(&self) -> windows_core::Result<IWICStream> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateStream)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateColorContext(&self) -> windows_core::Result<IWICColorContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateColorContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateColorTransformer(&self) -> windows_core::Result<IWICColorTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateColorTransformer)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmap(
        &self,
        uiwidth: UINT,
        uiheight: UINT,
        pixelformat: *const windows_core::GUID,
        option: WICBitmapCreateCacheOption,
    ) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmap)(
                windows_core::Interface::as_raw(self),
                uiwidth,
                uiheight,
                pixelformat,
                option,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromSource<P0>(
        &self,
        pibitmapsource: P0,
        option: WICBitmapCreateCacheOption,
    ) -> windows_core::Result<IWICBitmap>
    where
        P0: windows_core::Param<IWICBitmapSource>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromSource)(
                windows_core::Interface::as_raw(self),
                pibitmapsource.param().abi(),
                option,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromSourceRect<P0>(
        &self,
        pibitmapsource: P0,
        x: UINT,
        y: UINT,
        width: UINT,
        height: UINT,
    ) -> windows_core::Result<IWICBitmap>
    where
        P0: windows_core::Param<IWICBitmapSource>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromSourceRect)(
                windows_core::Interface::as_raw(self),
                pibitmapsource.param().abi(),
                x,
                y,
                width,
                height,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromMemory(
        &self,
        uiwidth: UINT,
        uiheight: UINT,
        pixelformat: *const windows_core::GUID,
        cbstride: UINT,
        cbbuffersize: UINT,
        pbbuffer: *mut BYTE,
    ) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromMemory)(
                windows_core::Interface::as_raw(self),
                uiwidth,
                uiheight,
                pixelformat,
                cbstride,
                cbbuffersize,
                pbbuffer,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromHBITMAP(
        &self,
        hbitmap: HBITMAP,
        hpalette: Option<HPALETTE>,
        options: WICBitmapAlphaChannelOption,
    ) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromHBITMAP)(
                windows_core::Interface::as_raw(self),
                hbitmap,
                hpalette.unwrap_or(core::mem::zeroed()) as _,
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromHICON(&self, hicon: HICON) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromHICON)(
                windows_core::Interface::as_raw(self),
                hicon,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateComponentEnumerator(
        &self,
        componenttypes: DWORD,
        options: DWORD,
    ) -> windows_core::Result<IEnumUnknown> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateComponentEnumerator)(
                windows_core::Interface::as_raw(self),
                componenttypes,
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateFastMetadataEncoderFromDecoder<P0>(
        &self,
        pidecoder: P0,
    ) -> windows_core::Result<IWICFastMetadataEncoder>
    where
        P0: windows_core::Param<IWICBitmapDecoder>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFastMetadataEncoderFromDecoder)(
                windows_core::Interface::as_raw(self),
                pidecoder.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateFastMetadataEncoderFromFrameDecode<P0>(
        &self,
        piframedecoder: P0,
    ) -> windows_core::Result<IWICFastMetadataEncoder>
    where
        P0: windows_core::Param<IWICBitmapFrameDecode>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFastMetadataEncoderFromFrameDecode)(
                windows_core::Interface::as_raw(self),
                piframedecoder.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateQueryWriter(
        &self,
        guidmetadataformat: *const windows_core::GUID,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICMetadataQueryWriter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateQueryWriter)(
                windows_core::Interface::as_raw(self),
                guidmetadataformat,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateQueryWriterFromReader<P0>(
        &self,
        piqueryreader: P0,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICMetadataQueryWriter>
    where
        P0: windows_core::Param<IWICMetadataQueryReader>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateQueryWriterFromReader)(
                windows_core::Interface::as_raw(self),
                piqueryreader.param().abi(),
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IWICImagingFactory_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub CreateDecoderFromFilename: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        *const windows_core::GUID,
        DWORD,
        WICDecodeOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateDecoderFromStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        WICDecodeOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateDecoderFromFileHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ULONG_PTR,
        *const windows_core::GUID,
        WICDecodeOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateComponentInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateDecoder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateEncoder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreatePalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFormatConverter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapScaler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapClipper: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFlipRotator: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateColorContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateColorTransformer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const windows_core::GUID,
        WICBitmapCreateCacheOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromSource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        WICBitmapCreateCacheOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromSourceRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        UINT,
        UINT,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromMemory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const windows_core::GUID,
        UINT,
        UINT,
        *mut BYTE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromHBITMAP: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HBITMAP,
        HPALETTE,
        WICBitmapAlphaChannelOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromHICON: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HICON,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateComponentEnumerator: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DWORD,
        DWORD,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFastMetadataEncoderFromDecoder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub CreateFastMetadataEncoderFromFrameDecode:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub CreateQueryWriter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateQueryWriterFromReader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICMetadataQueryReader,
    IWICMetadataQueryReader_Vtbl,
    0x30989668_e1c9_4597_b395_458eedb808df
);
windows_core::imp::interface_hierarchy!(IWICMetadataQueryReader, windows_core::IUnknown);
#[repr(C)]
pub struct IWICMetadataQueryReader_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    GetContainerFormat: usize,
    GetLocation: usize,
    GetMetadataByName: usize,
    GetEnumerator: usize,
}
windows_core::imp::define_interface!(
    IWICMetadataQueryWriter,
    IWICMetadataQueryWriter_Vtbl,
    0xa721791a_0def_4d06_bd91_2118bf1db10b
);
impl core::ops::Deref for IWICMetadataQueryWriter {
    type Target = IWICMetadataQueryReader;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICMetadataQueryWriter,
    windows_core::IUnknown,
    IWICMetadataQueryReader
);
#[repr(C)]
pub struct IWICMetadataQueryWriter_Vtbl {
    pub base__: IWICMetadataQueryReader_Vtbl,
    SetMetadataByName: usize,
    RemoveMetadataByName: usize,
}
windows_core::imp::define_interface!(
    IWICPalette,
    IWICPalette_Vtbl,
    0x00000040_a8f2_4877_ba0a_fd2b6645fb94
);
windows_core::imp::interface_hierarchy!(IWICPalette, windows_core::IUnknown);
#[repr(C)]
pub struct IWICPalette_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    InitializePredefined: usize,
    InitializeCustom: usize,
    InitializeFromBitmap: usize,
    InitializeFromPalette: usize,
    GetType: usize,
    GetColorCount: usize,
    GetColors: usize,
    IsBlackWhite: usize,
    IsGrayscale: usize,
    HasAlpha: usize,
}
windows_core::imp::define_interface!(
    IWICStream,
    IWICStream_Vtbl,
    0x135ff860_22b7_4ddf_b0f6_218f4f299a43
);
impl core::ops::Deref for IWICStream {
    type Target = IStream;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICStream,
    windows_core::IUnknown,
    ISequentialStream,
    IStream
);
impl IWICStream {
    pub unsafe fn InitializeFromIStream<P0>(&self, pistream: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeFromIStream)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
            )
        }
    }
    pub unsafe fn InitializeFromFilename<P0>(
        &self,
        wzfilename: P0,
        dwdesiredaccess: DWORD,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeFromFilename)(
                windows_core::Interface::as_raw(self),
                wzfilename.param().abi(),
                dwdesiredaccess,
            )
        }
    }
    pub unsafe fn InitializeFromMemory(
        &self,
        pbbuffer: WICInProcPointer,
        cbbuffersize: DWORD,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeFromMemory)(
                windows_core::Interface::as_raw(self),
                pbbuffer,
                cbbuffersize,
            )
        }
    }
    pub unsafe fn InitializeFromIStreamRegion<P0>(
        &self,
        pistream: P0,
        uloffset: ULARGE_INTEGER,
        ulmaxsize: ULARGE_INTEGER,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeFromIStreamRegion)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                uloffset,
                ulmaxsize,
            )
        }
    }
}
#[repr(C)]
pub struct IWICStream_Vtbl {
    pub base__: IStream_Vtbl,
    pub InitializeFromIStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InitializeFromFilename: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        DWORD,
    ) -> windows_core::HRESULT,
    pub InitializeFromMemory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        WICInProcPointer,
        DWORD,
    ) -> windows_core::HRESULT,
    pub InitializeFromIStreamRegion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        ULARGE_INTEGER,
        ULARGE_INTEGER,
    ) -> windows_core::HRESULT,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union LARGE_INTEGER {
    pub Anonymous: LARGE_INTEGER_0,
    pub u: LARGE_INTEGER_1,
    pub QuadPart: LONGLONG,
}
impl Default for LARGE_INTEGER {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LARGE_INTEGER_0 {
    pub LowPart: DWORD,
    pub HighPart: LONG,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LARGE_INTEGER_1 {
    pub LowPart: DWORD,
    pub HighPart: LONG,
}
pub type LONG = i32;
pub type LONGLONG = i64;
pub type LONG_PTR = isize;
pub type LPARAM = isize;
pub type LPCVOID = *const core::ffi::c_void;
pub type LPMONITORINFO = *mut MONITORINFO;
pub type LPMSG = *mut MSG;
pub type LPRECT = *mut RECT;
pub type LPSECURITY_ATTRIBUTES = *mut SECURITY_ATTRIBUTES;
pub type LPSYSTEMTIME = *mut SYSTEMTIME;
pub type LPVOID = *mut core::ffi::c_void;
pub type LRESULT = isize;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LUID {
    pub LowPart: DWORD,
    pub HighPart: LONG,
}
pub const MB_ICONERROR: i32 = 16;
pub const MB_OK: i32 = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}
pub const MONITOR_DEFAULTTOPRIMARY: i32 = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}
impl Default for MSG {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub const MWMO_INPUTAVAILABLE: i32 = 4;
pub const PM_REMOVE: i32 = 1;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}
pub const QS_ALLINPUT: i32 = 7423;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SECURITY_ATTRIBUTES {
    pub nLength: DWORD,
    pub lpSecurityDescriptor: LPVOID,
    pub bInheritHandle: windows_core::BOOL,
}
impl Default for SECURITY_ATTRIBUTES {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub const SIZE_MINIMIZED: i32 = 1;
pub type SIZE_T = usize;
pub const SWP_NOACTIVATE: i32 = 16;
pub const SWP_NOZORDER: i32 = 4;
pub const SW_SHOW: i32 = 5;
pub const SW_SHOWDEFAULT: i32 = 10;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SYSTEMTIME {
    pub wYear: WORD,
    pub wMonth: WORD,
    pub wDayOfWeek: WORD,
    pub wDay: WORD,
    pub wHour: WORD,
    pub wMinute: WORD,
    pub wSecond: WORD,
    pub wMilliseconds: WORD,
}
pub type UINT = u32;
pub type UINT16 = u16;
pub type UINT64 = u64;
pub type UINT8 = u8;
#[repr(C)]
#[derive(Clone, Copy)]
pub union ULARGE_INTEGER {
    pub Anonymous: ULARGE_INTEGER_0,
    pub u: ULARGE_INTEGER_1,
    pub QuadPart: ULONGLONG,
}
impl Default for ULARGE_INTEGER {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ULARGE_INTEGER_0 {
    pub LowPart: DWORD,
    pub HighPart: DWORD,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ULARGE_INTEGER_1 {
    pub LowPart: DWORD,
    pub HighPart: DWORD,
}
pub type ULONGLONG = u64;
pub type ULONG_PTR = usize;
pub const VK_ESCAPE: i32 = 27;
pub const WAIT_OBJECT_0: windows_core::NTSTATUS = windows_core::NTSTATUS(0x0_u32 as _);
pub const WAIT_TIMEOUT: i32 = 258;
pub type WCHAR = u16;
pub const WICBITMAPDITHERTYPE_FORCE_DWORD: WICBitmapDitherType = 2147483647;
pub const WICBITMAPPALETTETYPE_FORCE_DWORD: WICBitmapPaletteType = 2147483647;
pub type WICBitmapAlphaChannelOption = i32;
pub type WICBitmapCreateCacheOption = i32;
pub type WICBitmapDitherType = i32;
pub const WICBitmapDitherTypeDualSpiral4x4: WICBitmapDitherType = 6;
pub const WICBitmapDitherTypeDualSpiral8x8: WICBitmapDitherType = 7;
pub const WICBitmapDitherTypeErrorDiffusion: WICBitmapDitherType = 8;
pub const WICBitmapDitherTypeNone: WICBitmapDitherType = 0;
pub const WICBitmapDitherTypeOrdered16x16: WICBitmapDitherType = 3;
pub const WICBitmapDitherTypeOrdered4x4: WICBitmapDitherType = 1;
pub const WICBitmapDitherTypeOrdered8x8: WICBitmapDitherType = 2;
pub const WICBitmapDitherTypeSolid: WICBitmapDitherType = 0;
pub const WICBitmapDitherTypeSpiral4x4: WICBitmapDitherType = 4;
pub const WICBitmapDitherTypeSpiral8x8: WICBitmapDitherType = 5;
pub type WICBitmapPaletteType = i32;
pub const WICBitmapPaletteTypeCustom: WICBitmapPaletteType = 0;
pub const WICBitmapPaletteTypeFixedBW: WICBitmapPaletteType = 2;
pub const WICBitmapPaletteTypeFixedGray16: WICBitmapPaletteType = 11;
pub const WICBitmapPaletteTypeFixedGray256: WICBitmapPaletteType = 12;
pub const WICBitmapPaletteTypeFixedGray4: WICBitmapPaletteType = 10;
pub const WICBitmapPaletteTypeFixedHalftone125: WICBitmapPaletteType = 6;
pub const WICBitmapPaletteTypeFixedHalftone216: WICBitmapPaletteType = 7;
pub const WICBitmapPaletteTypeFixedHalftone252: WICBitmapPaletteType = 8;
pub const WICBitmapPaletteTypeFixedHalftone256: WICBitmapPaletteType = 9;
pub const WICBitmapPaletteTypeFixedHalftone27: WICBitmapPaletteType = 4;
pub const WICBitmapPaletteTypeFixedHalftone64: WICBitmapPaletteType = 5;
pub const WICBitmapPaletteTypeFixedHalftone8: WICBitmapPaletteType = 3;
pub const WICBitmapPaletteTypeFixedWebPalette: WICBitmapPaletteType = 7;
pub const WICBitmapPaletteTypeMedianCut: WICBitmapPaletteType = 1;
pub const WICDecodeMetadataCacheOnDemand: WICDecodeOptions = 0;
pub const WICDecodeMetadataCacheOnLoad: WICDecodeOptions = 1;
pub type WICDecodeOptions = i32;
pub type WICInProcPointer = *mut u8;
pub const WICMETADATACACHEOPTION_FORCE_DWORD: WICDecodeOptions = 2147483647;
pub type WICPixelFormatGUID = windows_core::GUID;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WICRect {
    pub X: INT,
    pub Y: INT,
    pub Width: INT,
    pub Height: INT,
}
pub const WM_CLOSE: i32 = 16;
pub const WM_DESTROY: i32 = 2;
pub const WM_DPICHANGED: i32 = 736;
pub const WM_ERASEBKGND: i32 = 20;
pub const WM_KEYDOWN: i32 = 256;
pub const WM_NCCREATE: i32 = 129;
pub const WM_NCDESTROY: i32 = 130;
pub const WM_QUIT: i32 = 18;
pub const WM_SIZE: i32 = 5;
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: windows_core::PCWSTR,
    pub lpszClassName: windows_core::PCWSTR,
    pub hIconSm: HICON,
}
impl Default for WNDCLASSEXW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type WNDPROC = Option<
    unsafe extern "system" fn(
        param0: HWND,
        param1: UINT,
        param2: WPARAM,
        param3: LPARAM,
    ) -> LRESULT,
>;
pub type WORD = u16;
pub type WPARAM = usize;
pub const WS_OVERLAPPEDWINDOW: i32 = 13565952;
pub const WS_POPUP: u32 = 2147483648;
pub const WS_VISIBLE: i32 = 268435456;
