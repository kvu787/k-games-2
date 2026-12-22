// The Direct3D 12 device, and what submits commands to it and waits for them.

use std::mem::ManuallyDrop;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows_bindings_raw::*;
use windows_core::{Interface, PCWSTR, w};

use crate::error::{Check, Error, Result};

pub struct Gpu {
    pub list: ID3D12GraphicsCommandList,
    pub allocator: ID3D12CommandAllocator,
    fence: ID3D12Fence,
    fence_event: OwnedHandle,
    next_fence_value: u64,
    pub queue: ID3D12CommandQueue,
    pub device: ID3D12Device,
}

impl Gpu {
    // On the fastest GPU.
    pub fn new(factory: &IDXGIFactory6) -> Result<Self> {
        unsafe {
            let device = create_device(factory)?;
            set_debug_name(&device, w!("D3D12 Device"));
            if cfg!(debug_assertions)
                && let Ok(info_queue) = device.cast::<ID3D12InfoQueue>()
            {
                let _ = info_queue.SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_CORRUPTION, true);
                let _ = info_queue.SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_ERROR, true);
            }

            let queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                    Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                    Priority: D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
                    Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
                    NodeMask: 0,
                })
                .check("CreateCommandQueue")?;
            set_debug_name(&queue, w!("Direct Command Queue"));
            let allocator: ID3D12CommandAllocator = device
                .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)
                .check("CreateCommandAllocator")?;
            let list: ID3D12GraphicsCommandList = device
                .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
                .check("CreateCommandList")?;
            list.Close().check("Close initial command list")?;

            let fence = device
                .CreateFence(0, D3D12_FENCE_FLAG_NONE)
                .check("CreateFence")?;
            let fence_event = CreateEventW(
                std::ptr::null_mut(),
                false.into(),
                false.into(),
                PCWSTR::null(),
            );
            if fence_event.is_null() {
                return Err(Error::last_os_error("CreateEventW"));
            }
            Ok(Self {
                list,
                allocator,
                fence,
                fence_event: OwnedHandle::from_raw_handle(fence_event),
                next_fence_value: 1,
                queue,
                device,
            })
        }
    }

    // Closes the command list and runs it.
    pub fn submit(&self) -> Result<()> {
        unsafe {
            self.list.Close().check("Close command list")?;
            self.queue
                .ExecuteCommandLists(1, &*borrow::<ID3D12CommandList>(&self.list));
        }
        Ok(())
    }

    // Returns what `completed_fence` will be once the GPU has done everything submitted so far.
    pub fn signal(&mut self) -> Result<u64> {
        let value = self.next_fence_value;
        self.next_fence_value += 1;
        unsafe { self.queue.Signal(&self.fence, value) }.check("Signal fence")?;
        Ok(value)
    }

    pub fn completed_fence(&self) -> Result<u64> {
        match unsafe { self.fence.GetCompletedValue() } {
            u64::MAX => Err(self.device_removed_error()),
            value => Ok(value),
        }
    }

    pub fn wait_until_idle(&mut self) -> Result<()> {
        let value = self.signal()?;
        while self.completed_fence()? < value {
            unsafe {
                let event = self.fence_event.as_raw_handle();
                self.fence
                    .SetEventOnCompletion(value, event)
                    .check("Set fence event")?;
                if WaitForSingleObject(event, INFINITE) != WAIT_OBJECT_0.0 as u32 {
                    return Err(Error::last_os_error("Fence wait"));
                }
            }
        }
        Ok(())
    }

    // After the GPU was disconnected, crashed or had its driver updated.
    pub fn device_removed_error(&self) -> Error {
        Error::hresult(
            unsafe { self.device.GetDeviceRemovedReason() },
            "D3D12 device",
        )
    }
}

pub fn create_factory() -> Result<IDXGIFactory6> {
    let mut flags = 0;
    let mut factory: Option<IDXGIFactory6> = None;
    unsafe {
        if cfg!(debug_assertions) {
            // Only there if Windows' optional "Graphics Tools" feature is installed.
            let mut debug: Option<ID3D12Debug> = None;
            let result = D3D12GetDebugInterface(&ID3D12Debug::IID, (&raw mut debug).cast());
            if result.is_ok()
                && let Some(debug) = debug
            {
                debug.EnableDebugLayer();
                flags = DXGI_CREATE_FACTORY_DEBUG as u32;
            }
        }
        CreateDXGIFactory2(flags, &IDXGIFactory6::IID, (&raw mut factory).cast())
            .check("CreateDXGIFactory2")?;
    }
    Ok(factory.unwrap())
}

// Without tearing, Windows can limit the frame rate to the display's.
pub fn supports_tearing(factory: &IDXGIFactory6) -> bool {
    let mut supported = windows_core::BOOL(0);
    let result = unsafe {
        factory.CheckFeatureSupport(
            DXGI_FEATURE_PRESENT_ALLOW_TEARING,
            (&raw mut supported).cast(),
            size_of_val(&supported) as u32,
        )
    };
    result.is_ok() && supported.as_bool()
}

fn create_device(factory: &IDXGIFactory6) -> Result<ID3D12Device> {
    for index in 0.. {
        let adapter: windows_core::Result<IDXGIAdapter1> = unsafe {
            factory.EnumAdapterByGpuPreference(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
        };
        if adapter
            .as_ref()
            .is_err_and(|error| error.code() == DXGI_ERROR_NOT_FOUND)
        {
            break;
        }
        let adapter = adapter.check("Enumerate graphics adapters")?;
        let mut description = DXGI_ADAPTER_DESC1::default();
        unsafe { adapter.GetDesc1(&mut description) }.check("IDXGIAdapter1::GetDesc1")?;
        if description.Flags & DXGI_ADAPTER_FLAG_SOFTWARE as u32 != 0 {
            continue;
        }

        let mut device: Option<ID3D12Device> = None;
        let result = unsafe {
            D3D12CreateDevice(
                adapter.as_raw(),
                D3D_FEATURE_LEVEL_11_0,
                &ID3D12Device::IID,
                (&raw mut device).cast(),
            )
        };
        if result.is_ok()
            && let Some(device) = device
            && supports_shader_model_6_0(&device)
        {
            return Ok(device);
        }
    }
    Err(Error::new(
        "No GPU that supports DirectX 12 and Shader Model 6.0 was found.",
    ))
}

fn supports_shader_model_6_0(device: &ID3D12Device) -> bool {
    let mut support = D3D12_FEATURE_DATA_SHADER_MODEL {
        HighestShaderModel: D3D_SHADER_MODEL_6_0,
    };
    let result = unsafe {
        device.CheckFeatureSupport(
            D3D12_FEATURE_SHADER_MODEL,
            (&raw mut support).cast(),
            size_of_val(&support) as u32,
        )
    };
    result.is_ok() && support.HighestShaderModel >= D3D_SHADER_MODEL_6_0
}

// For the messages of Direct3D's debug layer, which only debug builds turn on.
pub fn set_debug_name(object: &ID3D12Object, name: PCWSTR) {
    if cfg!(debug_assertions) {
        let _ = unsafe { object.SetName(name) };
    }
}

// Passes an interface where the bindings want an `Option`, without changing its reference count.
// Don't use it for longer than `interface` lives.
pub fn borrow<T: Interface>(interface: &T) -> ManuallyDrop<Option<T>> {
    // An interface, and an `Option` of one, are both just the pointer.
    unsafe { std::mem::transmute_copy(interface) }
}

pub fn transition(
    resource: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: borrow(resource),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}
