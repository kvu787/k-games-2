//! Generates `library/windows-bindings-raw/src/bindings.rs`, which is checked in.
//!
//! The filters below only have what this repo uses. To bind more of the Windows API, add names to
//! them and run this again. When something is no longer used, remove it.
//!
//! Bindgen pulls in the types that a signature mentions, but these must be listed explicitly:
//!
//! - Enum values. Otherwise, you only get an `i32` alias for the enum type. List the values instead
//!   of the enum, because listing the enum binds all of its values.
//! - Interface methods, as `Interface::{Method, OtherMethod}`. Listing only the interface binds all
//!   of its methods, and every type that they mention.
//! - Methods from parent interfaces, under the parent that declares them. For example, to call
//!   `CreateSwapChainForHwnd` on an `IDXGIFactory6`, list `IDXGIFactory2::CreateSwapChainForHwnd`.

const WINDOW: &[&str] = &[
    // Functions
    "CreateWindowExW",
    "DefWindowProcW",
    "DestroyWindow",
    "DispatchMessageW",
    "GetClientRect",
    "GetMessageW",
    "GetModuleHandleW",
    "GetMonitorInfoW",
    "IsIconic",
    "IsWindow",
    "LoadCursorW",
    "MessageBoxW",
    "MonitorFromPoint",
    "MsgWaitForMultipleObjectsEx",
    "PeekMessageW",
    "PostQuitMessage",
    "RegisterClassExW",
    "SetProcessDpiAwarenessContext",
    "ShowWindow",
    "TranslateMessage",
    "UpdateWindow",
    // Constants
    "COLOR_WINDOW",
    "CW_USEDEFAULT",
    "DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2",
    "IDC_ARROW",
    "MB_ICONERROR",
    "MB_OK",
    "MONITOR_DEFAULTTOPRIMARY",
    "MWMO_INPUTAVAILABLE",
    "PM_REMOVE",
    "QS_ALLINPUT",
    "SW_SHOWDEFAULT",
    "VK_ESCAPE",
    "WM_DESTROY",
    "WM_DPICHANGED",
    "WM_ERASEBKGND",
    "WM_KEYDOWN",
    "WS_OVERLAPPEDWINDOW",
    "WS_POPUP",
    "WS_VISIBLE",
];

const TIME: &[&str] = &[
    "GetLocalTime",
];

/// DXGI has an object to wait on that says when it's ready for a frame.
const WAIT: &[&str] = &[
    // Functions
    "WaitForSingleObject",
    // Constants
    "INFINITE",
    "WAIT_OBJECT_0",
    "WAIT_TIMEOUT",
];

const IMAGE: &[&str] = &[
    // Functions
    "CoCreateInstance",
    "CoInitializeEx",
    "CoUninitialize",
    // Interfaces
    "IWICBitmapDecoder::GetFrame",
    "IWICBitmapSource::{CopyPixels, GetSize}",
    "IWICFormatConverter::Initialize",
    "IWICImagingFactory::{CreateDecoderFromStream, CreateFormatConverter, CreateStream}",
    "IWICStream::InitializeFromMemory",
    // Constants
    "CLSCTX_INPROC_SERVER",
    "CLSID_WICImagingFactory",
    "COINIT_MULTITHREADED",
    "GUID_WICPixelFormat32bppRGBA",
    "WICBitmapDitherTypeNone",
    "WICBitmapPaletteTypeCustom",
    "WICDecodeMetadataCacheOnLoad",
];

const DXGI: &[&str] = &[
    // Functions
    "CreateDXGIFactory2",
    // Interfaces
    "IDXGIAdapter1::GetDesc1",
    "IDXGIFactory2::CreateSwapChainForHwnd",
    "IDXGIFactory5::CheckFeatureSupport",
    "IDXGIFactory6::EnumAdapterByGpuPreference",
    "IDXGIFactory::MakeWindowAssociation",
    "IDXGISwapChain2::{GetFrameLatencyWaitableObject, SetMaximumFrameLatency}",
    "IDXGISwapChain3::GetCurrentBackBufferIndex",
    "IDXGISwapChain::{GetBuffer, Present}",
    // Constants
    "DXGI_ADAPTER_FLAG_SOFTWARE",
    "DXGI_ALPHA_MODE_IGNORE",
    "DXGI_CREATE_FACTORY_DEBUG",
    "DXGI_ERROR_DEVICE_REMOVED",
    "DXGI_ERROR_DEVICE_RESET",
    "DXGI_ERROR_NOT_FOUND",
    "DXGI_FEATURE_PRESENT_ALLOW_TEARING",
    "DXGI_FORMAT_D32_FLOAT",
    "DXGI_FORMAT_R32G32B32_FLOAT",
    "DXGI_FORMAT_R32_UINT",
    "DXGI_FORMAT_R8G8B8A8_TYPELESS",
    "DXGI_FORMAT_R8G8B8A8_UNORM",
    "DXGI_FORMAT_R8G8B8A8_UNORM_SRGB",
    "DXGI_FORMAT_UNKNOWN",
    "DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE",
    "DXGI_MWA_NO_ALT_ENTER",
    "DXGI_PRESENT_ALLOW_TEARING",
    "DXGI_SCALING_STRETCH",
    "DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING",
    "DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT",
    "DXGI_SWAP_EFFECT_FLIP_DISCARD",
    "DXGI_USAGE_RENDER_TARGET_OUTPUT",
];

const D3D12: &[&str] = &[
    // Functions
    "D3D12CreateDevice",
    "D3D12GetDebugInterface",
    "D3D12SerializeRootSignature",
    // Interfaces
    "ID3D12CommandAllocator::Reset",
    "ID3D12CommandQueue::{ExecuteCommandLists, Signal}",
    "ID3D12Debug::EnableDebugLayer",
    "ID3D12DescriptorHeap::{
        GetCPUDescriptorHandleForHeapStart,
        GetGPUDescriptorHandleForHeapStart,
    }",
    "ID3D12Device::{
        CheckFeatureSupport,
        CreateCommandAllocator,
        CreateCommandList,
        CreateCommandQueue,
        CreateCommittedResource,
        CreateDepthStencilView,
        CreateDescriptorHeap,
        CreateFence,
        CreateGraphicsPipelineState,
        CreateRenderTargetView,
        CreateRootSignature,
        CreateShaderResourceView,
        GetCopyableFootprints,
        GetDescriptorHandleIncrementSize,
        GetDeviceRemovedReason,
    }",
    "ID3D12Fence::GetCompletedValue",
    "ID3D12GraphicsCommandList::{
        ClearDepthStencilView,
        Close,
        CopyBufferRegion,
        CopyTextureRegion,
        DrawIndexedInstanced,
        DrawInstanced,
        IASetIndexBuffer,
        IASetPrimitiveTopology,
        IASetVertexBuffers,
        OMSetRenderTargets,
        RSSetScissorRects,
        RSSetViewports,
        Reset,
        ResourceBarrier,
        SetDescriptorHeaps,
        SetGraphicsRoot32BitConstants,
        SetGraphicsRootConstantBufferView,
        SetGraphicsRootDescriptorTable,
        SetGraphicsRootSignature,
        SetPipelineState,
    }",
    "ID3D12InfoQueue::SetBreakOnSeverity",
    "ID3D12Object::SetName",
    "ID3D12Resource::{GetGPUVirtualAddress, Map, Unmap}",
    // `ID3DBlob` is an alias for `ID3D10Blob`, and only the latter brings in the methods.
    "ID3D10Blob::{GetBufferPointer, GetBufferSize}",
    "ID3DBlob",
    // Structs
    "D3D12_FEATURE_DATA_SHADER_MODEL",
    // Constants
    "D3D12_BLEND_ONE",
    "D3D12_BLEND_OP_ADD",
    "D3D12_BLEND_ZERO",
    "D3D12_CLEAR_FLAG_DEPTH",
    "D3D12_COLOR_WRITE_ENABLE_ALL",
    "D3D12_COMMAND_LIST_TYPE_DIRECT",
    "D3D12_COMMAND_QUEUE_FLAG_NONE",
    "D3D12_COMMAND_QUEUE_PRIORITY_NORMAL",
    "D3D12_COMPARISON_FUNC_ALWAYS",
    "D3D12_COMPARISON_FUNC_LESS",
    "D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF",
    "D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT",
    "D3D12_CPU_PAGE_PROPERTY_UNKNOWN",
    "D3D12_CULL_MODE_NONE",
    "D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING",
    "D3D12_DEFAULT_STENCIL_READ_MASK",
    "D3D12_DEFAULT_STENCIL_WRITE_MASK",
    "D3D12_DEPTH_WRITE_MASK_ALL",
    "D3D12_DEPTH_WRITE_MASK_ZERO",
    "D3D12_DESCRIPTOR_HEAP_FLAG_NONE",
    "D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE",
    "D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV",
    "D3D12_DESCRIPTOR_HEAP_TYPE_DSV",
    "D3D12_DESCRIPTOR_HEAP_TYPE_RTV",
    "D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND",
    "D3D12_DESCRIPTOR_RANGE_TYPE_SRV",
    "D3D12_DSV_DIMENSION_TEXTURE2D",
    "D3D12_DSV_FLAG_NONE",
    "D3D12_FEATURE_SHADER_MODEL",
    "D3D12_FENCE_FLAG_NONE",
    "D3D12_FILL_MODE_SOLID",
    "D3D12_FILTER_MIN_MAG_MIP_LINEAR",
    "D3D12_FLOAT32_MAX",
    "D3D12_HEAP_FLAG_NONE",
    "D3D12_HEAP_TYPE_DEFAULT",
    "D3D12_HEAP_TYPE_UPLOAD",
    "D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_DISABLED",
    "D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA",
    "D3D12_LOGIC_OP_NOOP",
    "D3D12_MEMORY_POOL_UNKNOWN",
    "D3D12_MESSAGE_SEVERITY_CORRUPTION",
    "D3D12_MESSAGE_SEVERITY_ERROR",
    "D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE",
    "D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES",
    "D3D12_RESOURCE_BARRIER_FLAG_NONE",
    "D3D12_RESOURCE_BARRIER_TYPE_TRANSITION",
    "D3D12_RESOURCE_DIMENSION_BUFFER",
    "D3D12_RESOURCE_DIMENSION_TEXTURE2D",
    "D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL",
    "D3D12_RESOURCE_STATE_COMMON",
    "D3D12_RESOURCE_STATE_COPY_DEST",
    "D3D12_RESOURCE_STATE_DEPTH_WRITE",
    "D3D12_RESOURCE_STATE_GENERIC_READ",
    "D3D12_RESOURCE_STATE_INDEX_BUFFER",
    "D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE",
    "D3D12_RESOURCE_STATE_PRESENT",
    "D3D12_RESOURCE_STATE_RENDER_TARGET",
    "D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER",
    "D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS",
    "D3D12_ROOT_PARAMETER_TYPE_CBV",
    "D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE",
    "D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT",
    "D3D12_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS",
    "D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS",
    "D3D12_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS",
    "D3D12_RTV_DIMENSION_TEXTURE2D",
    "D3D12_SHADER_VISIBILITY_ALL",
    "D3D12_SHADER_VISIBILITY_PIXEL",
    "D3D12_SHADER_VISIBILITY_VERTEX",
    "D3D12_SRV_DIMENSION_TEXTURE2D",
    "D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK",
    "D3D12_TEXTURE_ADDRESS_MODE_CLAMP",
    "D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT",
    "D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX",
    "D3D12_TEXTURE_LAYOUT_ROW_MAJOR",
    "D3D12_TEXTURE_LAYOUT_UNKNOWN",
    "D3D_FEATURE_LEVEL_11_0",
    "D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST",
    "D3D_ROOT_SIGNATURE_VERSION_1",
    "D3D_SHADER_MODEL_6_0",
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
        .filters([WINDOW, TIME, WAIT, IMAGE, DXGI, D3D12].concat())
        .output(&output_path)
        .write();

    let output_path = output_path.display();
    if changed {
        println!("Updated '{output_path}'");
    } else {
        println!("Already up to date: '{output_path}'");
    }
}
