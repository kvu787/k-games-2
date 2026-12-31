// The Direct3D 12 device, and what submits commands to it and waits for them.

use std::mem::ManuallyDrop;
use std::time::Duration;

use wincore::Interface as _;

use crate::error::{Check, Error, Result};

pub struct Gpu {
    pub list: winapi::ID3D12GraphicsCommandList,
    pub allocator: winapi::ID3D12CommandAllocator,
    fence: winapi::ID3D12Fence,
    next_fence_value: u64,
    pub queue: winapi::ID3D12CommandQueue,
    pub device: winapi::ID3D12Device,
}

impl Gpu {
    // On the fastest GPU.
    pub fn new(factory: &winapi::IDXGIFactory6) -> Result<Self> {
        unsafe {
            let device = create_device(factory)?;
            set_debug_name(&device, wincore::w!("D3D12 Device"));
            if cfg!(debug_assertions)
                && let Ok(info_queue) = device.cast::<winapi::ID3D12InfoQueue>()
            {
                let _ = info_queue
                    .SetBreakOnSeverity(winapi::D3D12_MESSAGE_SEVERITY_CORRUPTION, true);
                let _ = info_queue.SetBreakOnSeverity(winapi::D3D12_MESSAGE_SEVERITY_ERROR, true);
            }

            let queue: winapi::ID3D12CommandQueue = device
                .CreateCommandQueue(&winapi::D3D12_COMMAND_QUEUE_DESC {
                    Type: winapi::D3D12_COMMAND_LIST_TYPE_DIRECT,
                    Priority: winapi::D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
                    Flags: winapi::D3D12_COMMAND_QUEUE_FLAG_NONE,
                    NodeMask: 0,
                })
                .check("CreateCommandQueue")?;
            set_debug_name(&queue, wincore::w!("Direct Command Queue"));
            let allocator: winapi::ID3D12CommandAllocator = device
                .CreateCommandAllocator(winapi::D3D12_COMMAND_LIST_TYPE_DIRECT)
                .check("CreateCommandAllocator")?;
            let list: winapi::ID3D12GraphicsCommandList = device
                .CreateCommandList(0, winapi::D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
                .check("CreateCommandList")?;
            list.Close().check("Close initial command list")?;

            let fence = device
                .CreateFence(0, winapi::D3D12_FENCE_FLAG_NONE)
                .check("CreateFence")?;
            Ok(Self {
                list,
                allocator,
                fence,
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
                .ExecuteCommandLists(1, &*borrow::<winapi::ID3D12CommandList>(&self.list));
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

    // Only for starting and quitting, because it can take a few milliseconds longer than the GPU.
    pub fn wait_until_idle(&mut self) -> Result<()> {
        let value = self.signal()?;
        // Polls instead of using an event, because setting one up can fail while the GPU is busy.
        while self.completed_fence()? < value {
            std::thread::sleep(Duration::from_millis(1));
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

pub fn create_factory() -> Result<winapi::IDXGIFactory6> {
    let mut flags = 0;
    let mut factory: Option<winapi::IDXGIFactory6> = None;
    unsafe {
        if cfg!(debug_assertions) {
            // Only there if Windows' optional "Graphics Tools" feature is installed.
            let mut debug: Option<winapi::ID3D12Debug> = None;
            let result = winapi::D3D12GetDebugInterface(
                &winapi::ID3D12Debug::IID,
                (&raw mut debug).cast(),
            );
            if result.is_ok()
                && let Some(debug) = debug
            {
                debug.EnableDebugLayer();
                flags = winapi::DXGI_CREATE_FACTORY_DEBUG as u32;
            }
        }
        winapi::CreateDXGIFactory2(flags, &winapi::IDXGIFactory6::IID, (&raw mut factory).cast())
            .check("CreateDXGIFactory2")?;
    }
    Ok(factory.unwrap())
}

// Without tearing, Windows can limit the frame rate to the display's.
pub fn supports_tearing(factory: &winapi::IDXGIFactory6) -> bool {
    let mut supported = wincore::BOOL(0);
    let result = unsafe {
        factory.CheckFeatureSupport(
            winapi::DXGI_FEATURE_PRESENT_ALLOW_TEARING,
            (&raw mut supported).cast(),
            size_of_val(&supported) as u32,
        )
    };
    result.is_ok() && supported.as_bool()
}

fn create_device(factory: &winapi::IDXGIFactory6) -> Result<winapi::ID3D12Device> {
    for index in 0.. {
        let adapter: wincore::Result<winapi::IDXGIAdapter1> = unsafe {
            factory.EnumAdapterByGpuPreference(index, winapi::DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
        };
        if adapter
            .as_ref()
            .is_err_and(|error| error.code() == winapi::DXGI_ERROR_NOT_FOUND)
        {
            break;
        }
        let adapter = adapter.check("Enumerate graphics adapters")?;
        let mut description = winapi::DXGI_ADAPTER_DESC1::default();
        unsafe { adapter.GetDesc1(&mut description) }.check("IDXGIAdapter1::GetDesc1")?;
        if description.Flags & winapi::DXGI_ADAPTER_FLAG_SOFTWARE as u32 != 0 {
            continue;
        }

        let mut device: Option<winapi::ID3D12Device> = None;
        let result = unsafe {
            winapi::D3D12CreateDevice(
                adapter.as_raw(),
                winapi::D3D_FEATURE_LEVEL_11_0,
                &winapi::ID3D12Device::IID,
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

fn supports_shader_model_6_0(device: &winapi::ID3D12Device) -> bool {
    let mut support = winapi::D3D12_FEATURE_DATA_SHADER_MODEL {
        HighestShaderModel: winapi::D3D_SHADER_MODEL_6_0,
    };
    let result = unsafe {
        device.CheckFeatureSupport(
            winapi::D3D12_FEATURE_SHADER_MODEL,
            (&raw mut support).cast(),
            size_of_val(&support) as u32,
        )
    };
    result.is_ok() && support.HighestShaderModel >= winapi::D3D_SHADER_MODEL_6_0
}

// For the messages of Direct3D's debug layer, which only debug builds turn on.
pub fn set_debug_name(object: &winapi::ID3D12Object, name: wincore::PCWSTR) {
    if cfg!(debug_assertions) {
        let _ = unsafe { object.SetName(name) };
    }
}

// Passes an interface where the bindings want an `Option`, without changing its reference count.
// Don't use it for longer than `interface` lives.
pub fn borrow<T: wincore::Interface>(interface: &T) -> ManuallyDrop<Option<T>> {
    // An interface, and an `Option` of one, are both just the pointer.
    unsafe { std::mem::transmute_copy(interface) }
}

pub fn transition(
    resource: &winapi::ID3D12Resource,
    before: winapi::D3D12_RESOURCE_STATES,
    after: winapi::D3D12_RESOURCE_STATES,
) -> winapi::D3D12_RESOURCE_BARRIER {
    winapi::D3D12_RESOURCE_BARRIER {
        Type: winapi::D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: winapi::D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: winapi::D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(winapi::D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: borrow(resource),
                Subresource: winapi::D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}
