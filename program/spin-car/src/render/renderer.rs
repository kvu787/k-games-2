// Draws the scene with Direct3D 12.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::time::Instant;

use wincore::Interface as _;

use super::gpu::{self, Gpu, borrow, transition};
use super::orthographic::{ObjectTransforms, Projection};
use super::pipelines::{self, Pipeline};
use super::resources::{self, SceneResources};
use super::simple_paint::GpuMaterial;
use crate::error::{Check, Error, Result};
use crate::math::matrix::Matrix;
use crate::settings::Settings;

// The car's five materials, then the sphere's.
pub const PAINT_MATERIAL_COUNT: usize = 6;

// For the lowest input latency: a frame starts only once the GPU has finished the last one, and
// DXGI queues at most one.
pub const BACK_BUFFER_COUNT: u32 = 2;
const MAX_PRESENT_LATENCY: u32 = 1;

const BACKGROUND_ASPECT_RATIO: f32 = 32.0 / 9.0;
const SWAP_CHAIN_FORMAT: winapi::DXGI_FORMAT = winapi::DXGI_FORMAT_R8G8B8A8_UNORM;
pub const RENDER_TARGET_FORMAT: winapi::DXGI_FORMAT = winapi::DXGI_FORMAT_R8G8B8A8_UNORM_SRGB;
pub const DEPTH_BUFFER_FORMAT: winapi::DXGI_FORMAT = winapi::DXGI_FORMAT_D32_FLOAT;

// The constant buffer has the car's transforms, then the sphere's, then all the materials.
const CONSTANT_ALIGNMENT: usize = winapi::D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT as usize;
const CAR_OFFSET: usize = 0;
const SPHERE_OFFSET: usize = CONSTANT_ALIGNMENT;
const MATERIALS_OFFSET: usize = 2 * CONSTANT_ALIGNMENT;
const CONSTANT_BUFFER_SIZE: usize = MATERIALS_OFFSET
    + size_of::<[GpuMaterial; PAINT_MATERIAL_COUNT]>().next_multiple_of(CONSTANT_ALIGNMENT);

// Fields are dropped in this order, so what depends on something else comes before it.
pub struct Renderer {
    animation_start: Instant,
    view: Matrix,
    projection: Projection,
    horizontal_uv_scale: f32,
    viewport: winapi::D3D12_VIEWPORT,
    scene_viewport: winapi::D3D12_VIEWPORT,
    scissor: winapi::D3D12_RECT,

    scene: SceneResources,
    constant_buffer: winapi::ID3D12Resource,
    // Stays mapped. The GPU reads it, so only write to it between frames.
    mapped_constants: *mut u8,

    background_pipeline: Pipeline,
    paint_pipeline: Pipeline,
    srv_heap: winapi::ID3D12DescriptorHeap,
    dsv_heap: winapi::ID3D12DescriptorHeap,
    rtv_heap: winapi::ID3D12DescriptorHeap,
    rtv_size: usize,
    _depth_buffer: winapi::ID3D12Resource,
    render_targets: [winapi::ID3D12Resource; BACK_BUFFER_COUNT as usize],

    // Signaled when DXGI is ready for another frame.
    presentation_ready: OwnedHandle,
    presentation_admitted: bool,
    last_frame_fence: u64,
    present_flags: u32,
    swap_chain: winapi::IDXGISwapChain3,
    gpu: Gpu,
}

impl Renderer {
    pub fn new(window: winapi::HWND, width: u32, height: u32, settings: &Settings) -> Result<Self> {
        if width == 0 || height == 0 {
            return Err(Error::new("The window has no size."));
        }
        let factory = gpu::create_factory()?;
        let mut gpu = Gpu::new(&factory)?;
        let tearing_supported = gpu::supports_tearing(&factory);
        let swap_chain = create_swap_chain(
            &factory,
            &gpu.queue,
            window,
            width,
            height,
            tearing_supported,
        )?;
        let presentation_ready = unsafe { swap_chain.GetFrameLatencyWaitableObject() };
        if presentation_ready.is_null() {
            return Err(Error::new(
                "DXGI did not provide a presentation wait handle.",
            ));
        }
        let presentation_ready = unsafe { OwnedHandle::from_raw_handle(presentation_ready) };

        let device = &gpu.device;
        let rtv_heap = resources::create_descriptor_heap(
            device,
            winapi::D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
            BACK_BUFFER_COUNT,
        )?;
        let dsv_heap =
            resources::create_descriptor_heap(device, winapi::D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1)?;
        let srv_heap = resources::create_descriptor_heap(
            device,
            winapi::D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            1,
        )?;
        let rtv_size = unsafe {
            device.GetDescriptorHandleIncrementSize(winapi::D3D12_DESCRIPTOR_HEAP_TYPE_RTV)
        } as usize;
        let background_pipeline = pipelines::create_background(device)?;
        let paint_pipeline = pipelines::create_paint(device)?;
        let render_targets =
            resources::create_render_targets(device, &swap_chain, &rtv_heap, rtv_size)?;
        let depth_buffer = resources::create_depth_buffer(device, &dsv_heap, width, height)?;
        let scene = SceneResources::create(&mut gpu, &srv_heap, settings)?;

        let constant_buffer = resources::create_upload_buffer(
            &gpu.device,
            CONSTANT_BUFFER_SIZE as u64,
            "constant buffer",
        )?;
        let mapped_constants = resources::map(&constant_buffer, "constant buffer")?;
        // The materials never change after this.
        let materials: [GpuMaterial; PAINT_MATERIAL_COUNT] =
            settings.paints.each_ref().map(|paint| paint.compile());
        unsafe {
            mapped_constants
                .add(MATERIALS_OFFSET)
                .cast::<[GpuMaterial; PAINT_MATERIAL_COUNT]>()
                .write(materials)
        };

        let (window_width, window_height) = (width as f32, height as f32);
        let window_aspect_ratio = window_width / window_height;
        // The scene is as wide as the background image, at most.
        let scene_width = window_width.min(window_height * BACKGROUND_ASPECT_RATIO);
        let viewport = winapi::D3D12_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: window_width,
            Height: window_height,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        let renderer = Self {
            animation_start: Instant::now(),
            view: create_view(),
            projection: Projection::new(
                5.0 * window_aspect_ratio.min(BACKGROUND_ASPECT_RATIO),
                5.0,
                1.0,
                20.0,
            )?,
            horizontal_uv_scale: window_aspect_ratio / BACKGROUND_ASPECT_RATIO,
            viewport,
            scene_viewport: winapi::D3D12_VIEWPORT {
                TopLeftX: (window_width - scene_width) * 0.5,
                Width: scene_width,
                ..viewport
            },
            scissor: winapi::D3D12_RECT {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            },
            scene,
            constant_buffer,
            mapped_constants,
            background_pipeline,
            paint_pipeline,
            srv_heap,
            dsv_heap,
            rtv_heap,
            rtv_size,
            _depth_buffer: depth_buffer,
            render_targets,
            presentation_ready,
            presentation_admitted: false,
            last_frame_fence: 0,
            present_flags: if tearing_supported {
                winapi::DXGI_PRESENT_ALLOW_TEARING
            } else {
                0
            },
            swap_chain,
            gpu,
        };

        // The sphere and the camera never move, so this is written only once.
        let sphere_radius = 0.4;
        let sphere_world =
            Matrix::scaling(sphere_radius) * Matrix::translation([1.5, sphere_radius, -1.5]);
        renderer.write_transforms(SPHERE_OFFSET, sphere_world)?;
        Ok(renderer)
    }

    // Whether the GPU and DXGI are ready for another frame. Doesn't wait for them.
    pub fn is_ready(&mut self) -> Result<bool> {
        if !self.presentation_admitted {
            let result =
                unsafe { winapi::WaitForSingleObject(self.presentation_ready.as_raw_handle(), 0) };
            if result == winapi::WAIT_OBJECT_0.0 as u32 {
                self.presentation_admitted = true;
            } else if result != winapi::WAIT_TIMEOUT as u32 {
                return Err(Error::last_os_error("Presentation readiness poll"));
            }
        }
        // Always checked, because it's also what notices that the GPU is gone.
        let gpu_is_done = self.gpu.completed_fence()? >= self.last_frame_fence;
        Ok(gpu_is_done && self.presentation_admitted)
    }

    // Only call this once `is_ready`.
    pub fn render(&mut self, car_is_stationary: bool) -> Result<()> {
        let back_buffer_index = unsafe { self.swap_chain.GetCurrentBackBufferIndex() } as usize;
        let (car_x, car_angle) = self.car_position_and_angle(car_is_stationary);
        let car_world = Matrix::scaling(0.25)
            * Matrix::rotation_y(car_angle)
            * Matrix::translation([car_x, 0.0, 0.0]);
        self.write_transforms(CAR_OFFSET, car_world)?;

        let render_target = &self.render_targets[back_buffer_index];
        let list = &self.gpu.list;
        unsafe {
            self.gpu
                .allocator
                .Reset()
                .check("Reset command allocator")?;
            list.Reset(&self.gpu.allocator, &self.background_pipeline.state)
                .check("Reset command list")?;
            list.RSSetViewports(1, &self.viewport);
            list.RSSetScissorRects(1, &self.scissor);
            list.ResourceBarrier(
                1,
                &transition(
                    render_target,
                    winapi::D3D12_RESOURCE_STATE_PRESENT,
                    winapi::D3D12_RESOURCE_STATE_RENDER_TARGET,
                ),
            );

            let mut rtv = self.rtv_heap.GetCPUDescriptorHandleForHeapStart();
            rtv.ptr += back_buffer_index * self.rtv_size;
            let dsv = self.dsv_heap.GetCPUDescriptorHandleForHeapStart();
            list.OMSetRenderTargets(1, Some(&rtv), false, Some(&dsv));

            self.draw_background();
            list.ClearDepthStencilView(
                dsv,
                winapi::D3D12_CLEAR_FLAG_DEPTH,
                1.0,
                0,
                0,
                std::ptr::null(),
            );
            self.draw_objects();

            list.ResourceBarrier(
                1,
                &transition(
                    render_target,
                    winapi::D3D12_RESOURCE_STATE_RENDER_TARGET,
                    winapi::D3D12_RESOURCE_STATE_PRESENT,
                ),
            );
        }
        self.gpu.submit()?;

        // A sync interval of 0: VSync is always off.
        let result = unsafe { self.swap_chain.Present(0, self.present_flags) };
        if result == winapi::DXGI_ERROR_DEVICE_REMOVED
            || result == winapi::DXGI_ERROR_DEVICE_RESET
        {
            return Err(self.gpu.device_removed_error());
        }
        result.check("Present")?;

        self.last_frame_fence = self.gpu.signal()?;
        self.presentation_admitted = false;
        Ok(())
    }

    fn draw_background(&self) {
        let list = &self.gpu.list;
        unsafe {
            list.RSSetViewports(1, &self.viewport);
            list.SetPipelineState(&self.background_pipeline.state);
            list.SetGraphicsRootSignature(&self.background_pipeline.root_signature);
            list.SetDescriptorHeaps(1, &*borrow(&self.srv_heap));
            list.SetGraphicsRootDescriptorTable(
                0,
                self.srv_heap.GetGPUDescriptorHandleForHeapStart(),
            );
            list.SetGraphicsRoot32BitConstants(
                1,
                1,
                (&raw const self.horizontal_uv_scale).cast(),
                0,
            );
            list.IASetPrimitiveTopology(winapi::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            list.DrawInstanced(3, 1, 0, 0);
        }
    }

    fn draw_objects(&self) {
        let list = &self.gpu.list;
        let scene = &self.scene;
        unsafe {
            list.RSSetViewports(1, &self.scene_viewport);
            list.SetPipelineState(&self.paint_pipeline.state);
            list.SetGraphicsRootSignature(&self.paint_pipeline.root_signature);
            let constants = self.constant_buffer.GetGPUVirtualAddress();
            list.SetGraphicsRootConstantBufferView(0, constants + CAR_OFFSET as u64);
            list.SetGraphicsRootConstantBufferView(1, constants + MATERIALS_OFFSET as u64);
            list.IASetPrimitiveTopology(winapi::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            list.IASetVertexBuffers(0, 1, Some(&scene.vertex_view));
            list.IASetIndexBuffer(Some(&scene.index_view));
            list.DrawIndexedInstanced(scene.car_index_count, 1, 0, 0, 0);
            list.SetGraphicsRootConstantBufferView(0, constants + SPHERE_OFFSET as u64);
            list.DrawIndexedInstanced(scene.sphere_index_count, 1, scene.car_index_count, 0, 0);
        }
    }

    // X and the angle around Y, in radians.
    fn car_position_and_angle(&self, stationary: bool) -> (f32, f32) {
        if stationary {
            // The mesh faces +Z. Facing +X puts the headlights at the lower right.
            return (0.0, std::f32::consts::FRAC_PI_2);
        }

        const MOVEMENT_SPEED: f64 = 8.0;
        const TRAVEL_DISTANCE: f64 = 7.0;
        const ROTATION_SPEED: f64 = std::f64::consts::FRAC_PI_2;
        let elapsed = self.animation_start.elapsed().as_secs_f64();
        let phase = (elapsed * MOVEMENT_SPEED + TRAVEL_DISTANCE) % (TRAVEL_DISTANCE * 4.0);
        let x = TRAVEL_DISTANCE - (phase - TRAVEL_DISTANCE * 2.0).abs();
        let angle = (elapsed * ROTATION_SPEED) % std::f64::consts::TAU;
        (x as f32, angle as f32)
    }

    fn write_transforms(&self, offset: usize, world: Matrix) -> Result<()> {
        let transforms = self.projection.object_transforms(&(world * self.view))?;
        unsafe {
            self.mapped_constants
                .add(offset)
                .cast::<ObjectTransforms>()
                .write(transforms)
        };
        Ok(())
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // The GPU must finish with everything before it's released. If this fails, either the GPU is
        // gone, or it couldn't be told to signal the fence. Then it might still be busy, which is
        // accepted because that's very unlikely and the program is about to exit.
        let _ = self.gpu.wait_until_idle();
        unsafe { self.constant_buffer.Unmap(0, None) };
    }
}

fn create_swap_chain(
    factory: &winapi::IDXGIFactory6,
    queue: &winapi::ID3D12CommandQueue,
    window: winapi::HWND,
    width: u32,
    height: u32,
    tearing_supported: bool,
) -> Result<winapi::IDXGISwapChain3> {
    let mut flags = winapi::DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;
    if tearing_supported {
        flags |= winapi::DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING;
    }
    let description = winapi::DXGI_SWAP_CHAIN_DESC1 {
        Width: width,
        Height: height,
        Format: SWAP_CHAIN_FORMAT,
        SampleDesc: winapi::DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: winapi::DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: BACK_BUFFER_COUNT,
        Scaling: winapi::DXGI_SCALING_STRETCH,
        SwapEffect: winapi::DXGI_SWAP_EFFECT_FLIP_DISCARD,
        AlphaMode: winapi::DXGI_ALPHA_MODE_IGNORE,
        Flags: flags as u32,
        ..Default::default()
    };
    unsafe {
        let swap_chain: winapi::IDXGISwapChain3 = factory
            .CreateSwapChainForHwnd(queue, window, &description, None, None)
            .check("CreateSwapChainForHwnd")?
            .cast()
            .check("Query IDXGISwapChain3")?;
        swap_chain
            .SetMaximumFrameLatency(MAX_PRESENT_LATENCY)
            .check("SetMaximumFrameLatency")?;
        factory
            .MakeWindowAssociation(window, winapi::DXGI_MWA_NO_ALT_ENTER as u32)
            .check("MakeWindowAssociation")?;
        Ok(swap_chain)
    }
}

// The camera looks at the origin from 45 degrees above the ground, halfway between +Z and +X.
fn create_view() -> Matrix {
    let distance = 5.0;
    let (sin, cos) = std::f32::consts::FRAC_PI_4.sin_cos();
    let eye = [distance * cos * sin, distance * sin, distance * cos * cos];
    Matrix::look_at_rh(eye, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0])
}
