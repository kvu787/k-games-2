//! Generates `library/windows-bindings-raw/src/bindings.rs`, which is checked in.
//!
//! To bind more of the Windows API, add names to the filters below and run this again.
//!
//! Bindgen pulls in the types that a signature mentions, but these must be listed explicitly:
//!
//! - Enums, to get their values. Otherwise, you only get an `i32` alias for the enum type.
//! - Parent interfaces, to call the methods they declare. For example, `EnumAdapters1` can't be
//!   called on an `IDXGIFactory4` unless `IDXGIFactory1` is listed too.

const WINDOW: &[&str] = &[
    // Functions
    "AdjustWindowRect",
    "CreateWindowExW",
    "DefWindowProcW",
    "DestroyWindow",
    "DispatchMessageW",
    "GetClientRect",
    "GetMessageW",
    "GetModuleHandleW",
    "GetMonitorInfoW",
    "GetWindowLongPtrW",
    "LoadCursorW",
    "MessageBoxW",
    "MonitorFromPoint",
    "MsgWaitForMultipleObjectsEx",
    "PeekMessageW",
    "PostQuitMessage",
    "RegisterClassExW",
    "SetProcessDpiAwarenessContext",
    "SetWindowLongPtrW",
    "SetWindowPos",
    "SetWindowTextW",
    "ShowWindow",
    "TranslateMessage",
    "UpdateWindow",
    // Structs
    "CREATESTRUCTW",
    // Constants
    "COLOR_WINDOW",
    "CS_HREDRAW",
    "CS_VREDRAW",
    "CW_USEDEFAULT",
    "DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2",
    "GWLP_USERDATA",
    "IDC_ARROW",
    "MB_ICONERROR",
    "MB_OK",
    "MONITOR_DEFAULTTOPRIMARY",
    "MWMO_INPUTAVAILABLE",
    "PM_REMOVE",
    "QS_ALLINPUT",
    "SIZE_MINIMIZED",
    "SWP_NOACTIVATE",
    "SWP_NOZORDER",
    "SW_SHOW",
    "SW_SHOWDEFAULT",
    "VK_ESCAPE",
    "WM_CLOSE",
    "WM_DESTROY",
    "WM_DPICHANGED",
    "WM_ERASEBKGND",
    "WM_KEYDOWN",
    "WM_NCCREATE",
    "WM_NCDESTROY",
    "WM_QUIT",
    "WM_SIZE",
    "WS_OVERLAPPEDWINDOW",
    "WS_POPUP",
    "WS_VISIBLE",
];

/// The time is for the name of `spin-car`'s log folder.
const TIME: &[&str] = &["GetLocalTime"];

/// Events are how the CPU waits for a D3D12 fence, and how DXGI says that it's ready for a frame.
const EVENT: &[&str] = &[
    // Functions
    "CloseHandle",
    "CreateEventW",
    "WaitForSingleObject",
    // Constants
    "INFINITE",
    "WAIT_OBJECT_0",
    "WAIT_TIMEOUT",
];

/// The Windows Imaging Component decodes `spin-car`'s background image.
const IMAGE: &[&str] = &[
    // Functions
    "CoCreateInstance",
    "CoInitializeEx",
    "CoUninitialize",
    // Interfaces
    "IWICBitmapDecoder",
    "IWICBitmapSource",
    "IWICFormatConverter",
    "IWICImagingFactory",
    "IWICStream",
    // Enums
    "WICBitmapDitherType",
    "WICBitmapPaletteType",
    "WICDecodeOptions",
    // Constants
    "CLSCTX_INPROC_SERVER",
    "CLSID_WICImagingFactory",
    "COINIT_MULTITHREADED",
    "GUID_WICPixelFormat32bppRGBA",
];

const DXGI: &[&str] = &[
    // Functions
    "CreateDXGIFactory2",
    // Interfaces
    "IDXGIAdapter",
    "IDXGIAdapter1",
    "IDXGIDeviceSubObject",
    "IDXGIFactory",
    "IDXGIFactory1",
    "IDXGIFactory2",
    "IDXGIFactory3",
    "IDXGIFactory4",
    "IDXGIFactory5",
    "IDXGIFactory6",
    "IDXGIObject",
    "IDXGISwapChain",
    "IDXGISwapChain1",
    "IDXGISwapChain2",
    "IDXGISwapChain3",
    // Enums
    "DXGI_ADAPTER_FLAG",
    "DXGI_ALPHA_MODE",
    "DXGI_FEATURE",
    "DXGI_FORMAT",
    "DXGI_GPU_PREFERENCE",
    "DXGI_SCALING",
    "DXGI_SWAP_CHAIN_FLAG",
    "DXGI_SWAP_EFFECT",
    // Constants
    "DXGI_CREATE_FACTORY_DEBUG",
    "DXGI_ERROR_DEVICE_REMOVED",
    "DXGI_ERROR_DEVICE_RESET",
    "DXGI_ERROR_NOT_FOUND",
    "DXGI_MWA_NO_ALT_ENTER",
    "DXGI_PRESENT_ALLOW_TEARING",
    "DXGI_USAGE_RENDER_TARGET_OUTPUT",
];

const D3D12: &[&str] = &[
    // Functions
    "D3D12CreateDevice",
    "D3D12GetDebugInterface",
    "D3D12SerializeRootSignature",
    // Interfaces
    "ID3D12CommandAllocator",
    "ID3D12CommandList",
    "ID3D12CommandQueue",
    "ID3D12Debug",
    "ID3D12DescriptorHeap",
    "ID3D12Device",
    "ID3D12DeviceChild",
    "ID3D12Fence",
    "ID3D12GraphicsCommandList",
    "ID3D12InfoQueue",
    "ID3D12Object",
    "ID3D12Pageable",
    "ID3D12PipelineState",
    "ID3D12Resource",
    "ID3D12RootSignature",
    // `ID3DBlob` is an alias for `ID3D10Blob`, and only the latter brings in the methods.
    "ID3D10Blob",
    "ID3DBlob",
    // Structs
    "D3D12_FEATURE_DATA_SHADER_MODEL",
    // Enums
    "D3D12_BLEND",
    "D3D12_BLEND_OP",
    "D3D12_CLEAR_FLAGS",
    "D3D12_COLOR_WRITE_ENABLE",
    "D3D12_COMMAND_LIST_TYPE",
    "D3D12_COMMAND_QUEUE_FLAGS",
    "D3D12_COMMAND_QUEUE_PRIORITY",
    "D3D12_COMPARISON_FUNC",
    "D3D12_CONSERVATIVE_RASTERIZATION_MODE",
    "D3D12_CPU_PAGE_PROPERTY",
    "D3D12_CULL_MODE",
    "D3D12_DEPTH_WRITE_MASK",
    "D3D12_DESCRIPTOR_HEAP_FLAGS",
    "D3D12_DESCRIPTOR_HEAP_TYPE",
    "D3D12_DESCRIPTOR_RANGE_TYPE",
    "D3D12_DSV_DIMENSION",
    "D3D12_DSV_FLAGS",
    "D3D12_FEATURE",
    "D3D12_FENCE_FLAGS",
    "D3D12_FILL_MODE",
    "D3D12_FILTER",
    "D3D12_HEAP_FLAGS",
    "D3D12_HEAP_TYPE",
    "D3D12_INDEX_BUFFER_STRIP_CUT_VALUE",
    "D3D12_INPUT_CLASSIFICATION",
    "D3D12_LOGIC_OP",
    "D3D12_MEMORY_POOL",
    "D3D12_MESSAGE_SEVERITY",
    "D3D12_PIPELINE_STATE_FLAGS",
    "D3D12_PRIMITIVE_TOPOLOGY_TYPE",
    "D3D12_RESOURCE_BARRIER_FLAGS",
    "D3D12_RESOURCE_BARRIER_TYPE",
    "D3D12_RESOURCE_DIMENSION",
    "D3D12_RESOURCE_FLAGS",
    "D3D12_RESOURCE_STATES",
    "D3D12_ROOT_PARAMETER_TYPE",
    "D3D12_ROOT_SIGNATURE_FLAGS",
    "D3D12_RTV_DIMENSION",
    "D3D12_SHADER_VISIBILITY",
    "D3D12_SRV_DIMENSION",
    "D3D12_STATIC_BORDER_COLOR",
    "D3D12_TEXTURE_ADDRESS_MODE",
    "D3D12_TEXTURE_COPY_TYPE",
    "D3D12_TEXTURE_LAYOUT",
    "D3D_FEATURE_LEVEL",
    "D3D_PRIMITIVE_TOPOLOGY",
    "D3D_ROOT_SIGNATURE_VERSION",
    "D3D_SHADER_MODEL",
    // Constants
    "D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT",
    "D3D12_DEFAULT_SAMPLE_MASK",
    "D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING",
    "D3D12_DEFAULT_STENCIL_READ_MASK",
    "D3D12_DEFAULT_STENCIL_WRITE_MASK",
    "D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND",
    "D3D12_FLOAT32_MAX",
    "D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES",
];

const SHADER_COMPILER: &[&str] = &[
    // Functions
    "D3DCompile",
    // Constants
    "D3DCOMPILE_DEBUG",
    "D3DCOMPILE_SKIP_OPTIMIZATION",
];

fn main() {
    // `cargo run` sets this variable. Don't read it with `env!`, because that bakes the path into
    // the executable. Worktrees that share a target folder can also share the executable, so it
    // could overwrite the bindings of another worktree.
    let package_dir = std::env::var("CARGO_MANIFEST_DIR").expect("run this with `cargo run`");
    // `absolute` resolves the `..` segments and makes the separators consistent.
    let output_path = std::path::absolute(format!(
        "{package_dir}/../../library/windows-bindings-raw/src/bindings.rs"
    ))
    .unwrap();

    // Bindgen's "minimal" style is the default, so there is no method that selects it. Don't call
    // `full()` or `sys()`, because those select the other styles.
    let changed = windows_bindgen::builder()
        .filters([WINDOW, TIME, EVENT, IMAGE, DXGI, D3D12, SHADER_COMPILER].concat())
        .output(&output_path)
        .write();

    let output_path = output_path.display();
    if changed {
        println!("Updated '{output_path}'");
    } else {
        println!("Already up to date: '{output_path}'");
    }
}
