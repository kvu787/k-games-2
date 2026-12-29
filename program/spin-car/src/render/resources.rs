// The textures and buffers that the GPU uses.

use std::ptr::null_mut;

use windows_bindings_raw::*;
use windows_core::w;

use super::gpu::{Gpu, borrow, set_debug_name, transition};
use super::renderer::{
    BACK_BUFFER_COUNT, DEPTH_BUFFER_FORMAT, PAINT_MATERIAL_COUNT, RENDER_TARGET_FORMAT,
};
use super::{background_image, car_mesh, simple_paint};
use crate::error::{Check, Error, Result};
use crate::math::mesh::{Mesh, Vertex};
use crate::math::uv_sphere;
use crate::settings::Settings;

const SINGLE_SAMPLE: DXGI_SAMPLE_DESC = DXGI_SAMPLE_DESC {
    Count: 1,
    Quality: 0,
};

// What is drawn, in the GPU's own memory. The sphere's indices come after the car's.
pub struct SceneResources {
    pub vertex_view: D3D12_VERTEX_BUFFER_VIEW,
    pub index_view: D3D12_INDEX_BUFFER_VIEW,
    pub car_index_count: u32,
    pub sphere_index_count: u32,
    // The views above, and the one in the descriptor heap, only point to these.
    _vertex_buffer: ID3D12Resource,
    _index_buffer: ID3D12Resource,
    _background: ID3D12Resource,
}

impl SceneResources {
    // Puts the view of the background in `srv_heap`.
    pub fn create(
        gpu: &mut Gpu,
        srv_heap: &ID3D12DescriptorHeap,
        settings: &Settings,
    ) -> Result<Self> {
        let mesh = create_mesh(settings)?;
        let background_pixels = background_image::decode()?;
        let vertices = bytes_of(&mesh.vertices);
        let indices = bytes_of(&mesh.indices);

        let device = &gpu.device;
        let vertex_buffer = create_buffer(device, vertices.len() as u64, "vertex buffer")?;
        let index_buffer = create_buffer(device, indices.len() as u64, "index buffer")?;
        let background_description = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(background_image::WIDTH),
            Height: background_image::HEIGHT,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT_R8G8B8A8_TYPELESS,
            SampleDesc: SINGLE_SAMPLE,
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            ..Default::default()
        };
        let background = create_resource(
            device,
            D3D12_HEAP_TYPE_DEFAULT,
            &background_description,
            D3D12_RESOURCE_STATE_COPY_DEST,
            None,
            "background texture",
        )?;
        set_debug_name(&vertex_buffer, w!("Scene vertex buffer"));
        set_debug_name(&index_buffer, w!("Scene index buffer"));
        set_debug_name(&background, w!("Flattened scene background"));

        // The GPU copies from these.
        let vertex_upload = create_filled_upload_buffer(device, vertices, "vertex upload buffer")?;
        let index_upload = create_filled_upload_buffer(device, indices, "index upload buffer")?;
        let (background_upload, background_footprint) =
            create_background_upload(device, &background_description, &background_pixels)?;

        unsafe {
            gpu.allocator
                .Reset()
                .check("Reset upload command allocator")?;
            gpu.list
                .Reset(&gpu.allocator, None)
                .check("Reset upload command list")?;
            gpu.list
                .CopyBufferRegion(&vertex_buffer, 0, &vertex_upload, 0, vertices.len() as u64);
            gpu.list
                .CopyBufferRegion(&index_buffer, 0, &index_upload, 0, indices.len() as u64);
            let destination = D3D12_TEXTURE_COPY_LOCATION {
                pResource: borrow(&background),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    SubresourceIndex: 0,
                },
            };
            let source = D3D12_TEXTURE_COPY_LOCATION {
                pResource: borrow(&background_upload),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: background_footprint,
                },
            };
            gpu.list
                .CopyTextureRegion(&destination, 0, 0, 0, &source, None);
            let barriers = [
                transition(
                    &vertex_buffer,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER,
                ),
                transition(
                    &index_buffer,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_INDEX_BUFFER,
                ),
                transition(
                    &background,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                ),
            ];
            gpu.list
                .ResourceBarrier(barriers.len() as u32, barriers.as_ptr());
        }
        gpu.submit()?;
        gpu.wait_until_idle()?;

        unsafe {
            gpu.device.CreateShaderResourceView(
                &background,
                Some(&D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING as u32,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV {
                            MipLevels: 1,
                            ..Default::default()
                        },
                    },
                }),
                srv_heap.GetCPUDescriptorHandleForHeapStart(),
            );
            let car_index_count = car_mesh::INDICES.len() as u32;
            Ok(Self {
                vertex_view: D3D12_VERTEX_BUFFER_VIEW {
                    BufferLocation: vertex_buffer.GetGPUVirtualAddress(),
                    SizeInBytes: vertices.len() as u32,
                    StrideInBytes: size_of::<Vertex>() as u32,
                },
                index_view: D3D12_INDEX_BUFFER_VIEW {
                    BufferLocation: index_buffer.GetGPUVirtualAddress(),
                    SizeInBytes: indices.len() as u32,
                    Format: DXGI_FORMAT_R32_UINT,
                },
                car_index_count,
                sphere_index_count: mesh.indices.len() as u32 - car_index_count,
                _vertex_buffer: vertex_buffer,
                _index_buffer: index_buffer,
                _background: background,
            })
        }
    }
}

// The car, then the sphere.
fn create_mesh(settings: &Settings) -> Result<Mesh> {
    let sphere_material = PAINT_MATERIAL_COUNT as u32 - 1;
    let sphere = uv_sphere::generate(
        settings.sphere_u_resolution,
        settings.sphere_v_resolution,
        sphere_material,
    );
    let mut mesh = Mesh {
        vertices: car_mesh::VERTICES.to_vec(),
        indices: car_mesh::INDICES.iter().copied().map(u32::from).collect(),
    };
    let first_sphere_vertex = mesh.vertices.len() as u32;
    mesh.vertices.extend(sphere.vertices);
    mesh.indices.extend(
        sphere
            .indices
            .iter()
            .map(|index| first_sphere_vertex + index),
    );
    simple_paint::validate_mesh(&mesh, PAINT_MATERIAL_COUNT as u32)?;
    Ok(mesh)
}

// Texture rows must be padded for the GPU, so this copies them one at a time.
fn create_background_upload(
    device: &ID3D12Device,
    description: &D3D12_RESOURCE_DESC,
    pixels: &[u8],
) -> Result<(ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)> {
    let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
    let (mut row_count, mut row_size, mut size) = (0, 0, 0);
    unsafe {
        device.GetCopyableFootprints(
            description,
            0,
            1,
            0,
            Some(&mut footprint),
            Some(&mut row_count),
            Some(&mut row_size),
            Some(&mut size),
        )
    };
    if (row_count, row_size)
        != (
            background_image::HEIGHT,
            u64::from(background_image::BYTES_PER_ROW),
        )
    {
        return Err(Error::new("Unexpected background texture copy footprint."));
    }

    let name = "background upload buffer";
    let upload = create_upload_buffer(device, size, name)?;
    let mapped = map(&upload, name)?;
    let (rows, _) = pixels.as_chunks::<{ background_image::BYTES_PER_ROW as usize }>();
    for (index, row) in rows.iter().enumerate() {
        let offset = footprint.Offset as usize + index * footprint.Footprint.RowPitch as usize;
        unsafe {
            mapped
                .add(offset)
                .copy_from_nonoverlapping(row.as_ptr(), row.len())
        };
    }
    unsafe { upload.Unmap(0, None) };
    Ok((upload, footprint))
}

pub fn create_render_targets(
    device: &ID3D12Device,
    swap_chain: &IDXGISwapChain3,
    rtv_heap: &ID3D12DescriptorHeap,
    rtv_size: usize,
) -> Result<[ID3D12Resource; BACK_BUFFER_COUNT as usize]> {
    // The swap chain can't be sRGB, but its views can.
    let description = D3D12_RENDER_TARGET_VIEW_DESC {
        Format: RENDER_TARGET_FORMAT,
        ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D,
        ..Default::default()
    };
    let create = |index: u32| -> Result<ID3D12Resource> {
        unsafe {
            let render_target: ID3D12Resource =
                swap_chain.GetBuffer(index).check("Get swap-chain buffer")?;
            let mut descriptor = rtv_heap.GetCPUDescriptorHandleForHeapStart();
            descriptor.ptr += index as usize * rtv_size;
            device.CreateRenderTargetView(&render_target, Some(&description), descriptor);
            Ok(render_target)
        }
    };
    Ok([create(0)?, create(1)?])
}

pub fn create_depth_buffer(
    device: &ID3D12Device,
    dsv_heap: &ID3D12DescriptorHeap,
    width: u32,
    height: u32,
) -> Result<ID3D12Resource> {
    let depth_buffer = create_resource(
        device,
        D3D12_HEAP_TYPE_DEFAULT,
        &D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(width),
            Height: height,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DEPTH_BUFFER_FORMAT,
            SampleDesc: SINGLE_SAMPLE,
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL,
            ..Default::default()
        },
        D3D12_RESOURCE_STATE_DEPTH_WRITE,
        // What it's always cleared to, which makes clearing it fast.
        Some(&D3D12_CLEAR_VALUE {
            Format: DEPTH_BUFFER_FORMAT,
            Anonymous: D3D12_CLEAR_VALUE_0 {
                DepthStencil: D3D12_DEPTH_STENCIL_VALUE {
                    Depth: 1.0,
                    Stencil: 0,
                },
            },
        }),
        "depth buffer",
    )?;
    let description = D3D12_DEPTH_STENCIL_VIEW_DESC {
        Format: DEPTH_BUFFER_FORMAT,
        ViewDimension: D3D12_DSV_DIMENSION_TEXTURE2D,
        Flags: D3D12_DSV_FLAG_NONE,
        ..Default::default()
    };
    unsafe {
        device.CreateDepthStencilView(
            &depth_buffer,
            Some(&description),
            dsv_heap.GetCPUDescriptorHandleForHeapStart(),
        )
    };
    Ok(depth_buffer)
}

pub fn create_descriptor_heap(
    device: &ID3D12Device,
    kind: D3D12_DESCRIPTOR_HEAP_TYPE,
    count: u32,
) -> Result<ID3D12DescriptorHeap> {
    let is_for_shaders = kind == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
    let description = D3D12_DESCRIPTOR_HEAP_DESC {
        Type: kind,
        NumDescriptors: count,
        Flags: if is_for_shaders {
            D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE
        } else {
            D3D12_DESCRIPTOR_HEAP_FLAG_NONE
        },
        NodeMask: 0,
    };
    unsafe { device.CreateDescriptorHeap(&description) }.check("Create descriptor heap")
}

// In the GPU's own memory.
fn create_buffer(device: &ID3D12Device, size: u64, name: &str) -> Result<ID3D12Resource> {
    let description = buffer_description(size);
    create_resource(
        device,
        D3D12_HEAP_TYPE_DEFAULT,
        &description,
        D3D12_RESOURCE_STATE_COMMON,
        None,
        name,
    )
}

// In memory that the CPU writes to and the GPU reads.
pub fn create_upload_buffer(
    device: &ID3D12Device,
    size: u64,
    name: &str,
) -> Result<ID3D12Resource> {
    let description = buffer_description(size);
    create_resource(
        device,
        D3D12_HEAP_TYPE_UPLOAD,
        &description,
        D3D12_RESOURCE_STATE_GENERIC_READ,
        None,
        name,
    )
}

fn create_filled_upload_buffer(
    device: &ID3D12Device,
    contents: &[u8],
    name: &str,
) -> Result<ID3D12Resource> {
    let upload = create_upload_buffer(device, contents.len() as u64, name)?;
    unsafe {
        map(&upload, name)?.copy_from_nonoverlapping(contents.as_ptr(), contents.len());
        upload.Unmap(0, None);
    }
    Ok(upload)
}

// The memory of an upload buffer. Only write to it, because reading it is very slow.
pub fn map(upload: &ID3D12Resource, name: &str) -> Result<*mut u8> {
    let mut mapped = null_mut();
    let nothing_read = D3D12_RANGE { Begin: 0, End: 0 };
    unsafe { upload.Map(0, Some(&nothing_read), Some(&mut mapped)) }
        .check(&format!("Map {name}"))?;
    Ok(mapped.cast())
}

fn buffer_description(size: u64) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT_UNKNOWN,
        SampleDesc: SINGLE_SAMPLE,
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    }
}

fn create_resource(
    device: &ID3D12Device,
    heap: D3D12_HEAP_TYPE,
    description: &D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
    clear_value: Option<&D3D12_CLEAR_VALUE>,
    name: &str,
) -> Result<ID3D12Resource> {
    let heap = D3D12_HEAP_PROPERTIES {
        Type: heap,
        CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
        MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
        CreationNodeMask: 1,
        VisibleNodeMask: 1,
    };
    let clear_value = clear_value.map(std::ptr::from_ref);
    let mut resource = None;
    unsafe {
        device.CreateCommittedResource(
            &heap,
            D3D12_HEAP_FLAG_NONE,
            description,
            state,
            clear_value,
            &mut resource,
        )
    }
    .check(&format!("Create {name}"))?;
    Ok(resource.unwrap())
}

fn bytes_of<T>(values: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), size_of_val(values)) }
}
