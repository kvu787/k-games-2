// The CPU side of the SimplePaint shader, shaders/SimplePaint.hlsl.

use std::f64::consts::PI;

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::math::mesh::Mesh;

// The shader needs values a little away from 0 and 1.
const MARGIN: f64 = 1.0 / 1024.0;
const INTERIOR_MAXIMUM: f64 = 1.0 - MARGIN;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Paint {
    // sRGB.
    pub base_color: [f64; 3],
    // The base color is at a tone of 1 - brightness.
    pub brightness: f64,
    // How far the light side is moved. 0 turns this off.
    pub shift: f64,
    // Which way it is moved: counterclockwise on the screen, where 0 is right.
    pub rotation_degrees: f64,
    // The tones that face away from the camera and toward it. Either can be the larger one.
    pub dark_point: f64,
    pub light_point: f64,
}

// Five HLSL float4 registers.
#[derive(Clone, Copy, Default)]
#[repr(C, align(16))]
pub struct GpuMaterial {
    // cos(-rotation), sin(-rotation), sqrt((1-shift)/(1+shift)), and 1 if there is a shift.
    warp: [f32; 4],
    // In these, the fourth value is unused.
    numerator_dark: [f32; 4],
    numerator_light: [f32; 4],
    complement_dark: [f32; 4],
    complement_light: [f32; 4],
}

const _: () = assert!(size_of::<GpuMaterial>() == 80);

impl Paint {
    pub fn validate(&self) -> Result<()> {
        let [red, green, blue] = self.base_color;
        for (name, value, minimum, maximum) in [
            ("R", red, MARGIN, INTERIOR_MAXIMUM),
            ("G", green, MARGIN, INTERIOR_MAXIMUM),
            ("B", blue, MARGIN, INTERIOR_MAXIMUM),
            ("Brightness", self.brightness, MARGIN, INTERIOR_MAXIMUM),
            ("Shift", self.shift, 0.0, INTERIOR_MAXIMUM),
            ("Dark Point", self.dark_point, 0.0, INTERIOR_MAXIMUM),
            ("Light Point", self.light_point, MARGIN, 1.0),
        ] {
            if !(minimum..=maximum).contains(&value) {
                return Err(Error::new(format!(
                    "SimplePaint {name} must be finite and in [{minimum}, {maximum}]."
                )));
            }
        }
        if !(0.0..360.0).contains(&self.rotation_degrees) {
            return Err(Error::new(
                "SimplePaint Rotation must be finite and in [0, 360) degrees.",
            ));
        }
        Ok(())
    }

    // For paint that `validate` accepts.
    pub fn compile(&self) -> GpuMaterial {
        let radians = -self.rotation_degrees * PI / 180.0;
        let mut material = GpuMaterial {
            warp: [
                radians.cos() as f32,
                radians.sin() as f32,
                ((1.0 - self.shift) / (1.0 + self.shift)).sqrt() as f32,
                if self.shift == 0.0 { 0.0 } else { 1.0 },
            ],
            ..Default::default()
        };
        for (channel, &color) in self.base_color.iter().enumerate() {
            let color = decode_srgb(color);
            let a = color * self.brightness;
            let b = (1.0 - color) * (1.0 - self.brightness);
            let numerator_dark = a * self.dark_point;
            let numerator_light = a * self.light_point;
            let complement_dark = b * (1.0 - self.dark_point);
            let complement_light = b * (1.0 - self.light_point);
            // A common scale cancels out in the shader. This one makes the largest exactly 1.
            let scale = numerator_dark
                .max(numerator_light)
                .max(complement_dark)
                .max(complement_light);
            material.numerator_dark[channel] = (numerator_dark / scale) as f32;
            material.numerator_light[channel] = (numerator_light / scale) as f32;
            material.complement_dark[channel] = (complement_dark / scale) as f32;
            material.complement_light[channel] = (complement_light / scale) as f32;
        }
        material
    }
}

fn decode_srgb(value: f64) -> f64 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

// Makes sure that the shader never gets a normal of zero, which would have no color. The normals of
// each triangle must point roughly the same way, so that none in between can be zero.
pub fn validate_mesh(mesh: &Mesh, material_count: u32) -> Result<()> {
    if mesh.vertices.is_empty() || mesh.indices.is_empty() || !mesh.indices.len().is_multiple_of(3)
    {
        return Err(Error::new(
            "SimplePaint requires a nonempty indexed triangle mesh and materials.",
        ));
    }
    for vertex in &mesh.vertices {
        let normal = vertex.normal.map(f64::from);
        if !vertex.position.iter().all(|value| value.abs() <= 1.0e6)
            || !(0.25..=4.0).contains(&dot(normal, normal))
            || vertex.material >= material_count
        {
            return Err(Error::new(
                "SimplePaint vertex requires finite bounded position, normal length [0.5,2], and valid material index.",
            ));
        }
    }
    for triangle in mesh.indices.as_chunks::<3>().0 {
        if triangle
            .iter()
            .any(|&index| index as usize >= mesh.vertices.len())
        {
            return Err(Error::new("SimplePaint mesh index is out of bounds."));
        }
        let vertices = [0, 1, 2].map(|corner| mesh.vertices[triangle[corner] as usize]);
        if vertices
            .iter()
            .any(|vertex| vertex.material != vertices[0].material)
        {
            return Err(Error::new("SimplePaint triangles must have one material."));
        }
        let normals = vertices.map(|vertex| vertex.normal.map(f64::from));
        let sum: [f64; 3] =
            std::array::from_fn(|axis| normals[0][axis] + normals[1][axis] + normals[2][axis]);
        let length = dot(sum, sum).sqrt();
        if length == 0.0
            || normals
                .iter()
                .any(|&normal| dot(normal, sum) < 0.125 * length)
        {
            return Err(Error::new(
                "SimplePaint triangle normals must share a cone with projection at least 0.125.",
            ));
        }
    }
    Ok(())
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
