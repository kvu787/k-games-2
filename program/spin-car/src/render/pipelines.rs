// How each of the two shaders draws: the background image, and the painted car and sphere.

use std::ptr::null;

use windows_bindings_raw::*;
use windows_core::s;

use super::gpu::borrow;
use super::renderer::{DEPTH_BUFFER_FORMAT, RENDER_TARGET_FORMAT};
use crate::error::{Check, Error, Result};
use crate::math::mesh::Vertex;

pub struct Pipeline {
    pub root_signature: ID3D12RootSignature,
    pub state: ID3D12PipelineState,
}

// build.rs compiles these.
macro_rules! shader {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".dxil"))
    };
}

const DENY_UNUSED_STAGES: D3D12_ROOT_SIGNATURE_FLAGS =
    D3D12_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS
        | D3D12_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS
        | D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS;

// The image is parameter 0, and the horizontal UV scale is parameter 1.
pub fn create_background(device: &ID3D12Device) -> Result<Pipeline> {
    let image = D3D12_DESCRIPTOR_RANGE {
        RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
        NumDescriptors: 1,
        BaseShaderRegister: 0,
        RegisterSpace: 0,
        OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
    };
    let parameters = [
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                    NumDescriptorRanges: 1,
                    pDescriptorRanges: &image,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
        },
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                Constants: D3D12_ROOT_CONSTANTS {
                    ShaderRegister: 0,
                    RegisterSpace: 0,
                    Num32BitValues: 1,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_VERTEX,
        },
    ];
    let sampler = D3D12_STATIC_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        MipLODBias: 0.0,
        MaxAnisotropy: 1,
        ComparisonFunc: D3D12_COMPARISON_FUNC_ALWAYS,
        BorderColor: D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK,
        MinLOD: 0.0,
        MaxLOD: D3D12_FLOAT32_MAX,
        ShaderRegister: 0,
        RegisterSpace: 0,
        ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
    };
    let root_signature = create_root_signature(
        device,
        &D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: parameters.len() as u32,
            pParameters: parameters.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: DENY_UNUSED_STAGES,
        },
        "Create background root signature",
    )?;

    let depth = D3D12_DEPTH_STENCIL_DESC {
        DepthEnable: false.into(),
        DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ZERO,
        DepthFunc: D3D12_COMPARISON_FUNC_ALWAYS,
        ..without_stencil()
    };
    create_pipeline(
        device,
        root_signature,
        shader!("BackgroundVS"),
        shader!("BackgroundPS"),
        &[],
        depth,
        "Create background pipeline state",
    )
}

// The object's transforms are parameter 0, and the materials are parameter 1.
pub fn create_paint(device: &ID3D12Device) -> Result<Pipeline> {
    let constant_buffer = |register, visibility| D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_CBV,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Descriptor: D3D12_ROOT_DESCRIPTOR {
                ShaderRegister: register,
                RegisterSpace: 0,
            },
        },
        ShaderVisibility: visibility,
    };
    let parameters = [
        constant_buffer(0, D3D12_SHADER_VISIBILITY_VERTEX),
        constant_buffer(1, D3D12_SHADER_VISIBILITY_ALL),
    ];
    let root_signature = create_root_signature(
        device,
        &D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: parameters.len() as u32,
            pParameters: parameters.as_ptr(),
            NumStaticSamplers: 0,
            pStaticSamplers: null(),
            Flags: D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT
                | DENY_UNUSED_STAGES,
        },
        "Create scene root signature",
    )?;

    let input = |name, format, offset: usize| D3D12_INPUT_ELEMENT_DESC {
        SemanticName: name,
        SemanticIndex: 0,
        Format: format,
        InputSlot: 0,
        AlignedByteOffset: offset as u32,
        InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
        InstanceDataStepRate: 0,
    };
    let inputs = [
        input(
            s!("POSITION"),
            DXGI_FORMAT_R32G32B32_FLOAT,
            std::mem::offset_of!(Vertex, position),
        ),
        input(
            s!("NORMAL"),
            DXGI_FORMAT_R32G32B32_FLOAT,
            std::mem::offset_of!(Vertex, normal),
        ),
        input(
            s!("MATERIAL"),
            DXGI_FORMAT_R32_UINT,
            std::mem::offset_of!(Vertex, material),
        ),
    ];
    let depth = D3D12_DEPTH_STENCIL_DESC {
        DepthEnable: true.into(),
        DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ALL,
        DepthFunc: D3D12_COMPARISON_FUNC_LESS,
        ..without_stencil()
    };
    create_pipeline(
        device,
        root_signature,
        shader!("SimplePaintVS"),
        shader!("SimplePaintPS"),
        &inputs,
        depth,
        "Create scene pipeline state",
    )
}

fn without_stencil() -> D3D12_DEPTH_STENCIL_DESC {
    D3D12_DEPTH_STENCIL_DESC {
        StencilEnable: false.into(),
        StencilReadMask: D3D12_DEFAULT_STENCIL_READ_MASK as u8,
        StencilWriteMask: D3D12_DEFAULT_STENCIL_WRITE_MASK as u8,
        ..Default::default()
    }
}

fn create_root_signature(
    device: &ID3D12Device,
    description: &D3D12_ROOT_SIGNATURE_DESC,
    operation: &str,
) -> Result<ID3D12RootSignature> {
    let mut serialized: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    unsafe {
        let result = D3D12SerializeRootSignature(
            description,
            D3D_ROOT_SIGNATURE_VERSION_1,
            (&raw mut serialized).cast(),
            (&raw mut errors).cast(),
        );
        if let Some(errors) = errors {
            let details = std::slice::from_raw_parts(
                errors.GetBufferPointer().cast(),
                errors.GetBufferSize(),
            );
            return Err(Error::new(format!(
                "{operation} failed: {}",
                String::from_utf8_lossy(details)
            )));
        }
        result.check(operation)?;
        let serialized = serialized.unwrap();
        device
            .CreateRootSignature(0, serialized.GetBufferPointer(), serialized.GetBufferSize())
            .check(operation)
    }
}

fn create_pipeline(
    device: &ID3D12Device,
    root_signature: ID3D12RootSignature,
    vertex_shader: &[u8],
    pixel_shader: &[u8],
    inputs: &[D3D12_INPUT_ELEMENT_DESC],
    depth: D3D12_DEPTH_STENCIL_DESC,
    operation: &str,
) -> Result<Pipeline> {
    let bytecode = |shader: &[u8]| D3D12_SHADER_BYTECODE {
        pShaderBytecode: shader.as_ptr().cast(),
        BytecodeLength: shader.len(),
    };
    let mut blend = D3D12_BLEND_DESC::default();
    blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
        BlendEnable: false.into(),
        LogicOpEnable: false.into(),
        SrcBlend: D3D12_BLEND_ONE,
        DestBlend: D3D12_BLEND_ZERO,
        BlendOp: D3D12_BLEND_OP_ADD,
        SrcBlendAlpha: D3D12_BLEND_ONE,
        DestBlendAlpha: D3D12_BLEND_ZERO,
        BlendOpAlpha: D3D12_BLEND_OP_ADD,
        LogicOp: D3D12_LOGIC_OP_NOOP,
        RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL as u8,
    };
    let mut description = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
        pRootSignature: borrow(&root_signature),
        VS: bytecode(vertex_shader),
        PS: bytecode(pixel_shader),
        BlendState: blend,
        SampleMask: u32::MAX,
        RasterizerState: D3D12_RASTERIZER_DESC {
            FillMode: D3D12_FILL_MODE_SOLID,
            CullMode: D3D12_CULL_MODE_NONE,
            DepthClipEnable: true.into(),
            ConservativeRaster: D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF,
            ..Default::default()
        },
        DepthStencilState: depth,
        InputLayout: D3D12_INPUT_LAYOUT_DESC {
            pInputElementDescs: inputs.as_ptr(),
            NumElements: inputs.len() as u32,
        },
        IBStripCutValue: D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_DISABLED,
        PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
        NumRenderTargets: 1,
        DSVFormat: DEPTH_BUFFER_FORMAT,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        ..Default::default()
    };
    description.RTVFormats[0] = RENDER_TARGET_FORMAT;
    let state = unsafe { device.CreateGraphicsPipelineState(&description) }.check(operation)?;
    Ok(Pipeline {
        root_signature,
        state,
    })
}
