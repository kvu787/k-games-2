// The transforms that the SimplePaint shader needs, for an orthographic projection.

use crate::error::{Error, Result};
use crate::math::matrix::Matrix;

// Only clip XYZ. The vertex shader supplies W, which is always 1.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ObjectTransforms {
    world_to_clip: [[f32; 4]; 3],
    normal_to_view: [[f32; 4]; 3],
}

const _: () = assert!(size_of::<ObjectTransforms>() == 96);

pub struct Projection {
    scale: [f32; 3],
    depth_offset: f32,
}

impl Projection {
    pub fn new(width: f32, height: f32, near: f32, far: f32) -> Result<Self> {
        let sizes = 1.0e-4..=1.0e6;
        if !(sizes.contains(&width)
            && sizes.contains(&height)
            && near >= 0.0
            && far <= 1.0e6
            && far - near >= 1.0e-4)
        {
            return Err(Error::new(
                "Orthographic projection requires bounded positive dimensions and 0 <= near < far.",
            ));
        }
        let depth_scale = 1.0 / (near - far);
        Ok(Self {
            scale: [2.0 / width, 2.0 / height, depth_scale],
            depth_offset: depth_scale * near,
        })
    }

    pub fn object_transforms(&self, world_view: &Matrix) -> Result<ObjectTransforms> {
        // Only in debug builds, because this runs every frame for the car.
        if cfg!(debug_assertions) {
            check_world_view(world_view)?;
        }

        let [x, y, z, _] = world_view.transpose().rows();
        let columns = [x, y, z];
        let mut world_to_clip: [[f32; 4]; 3] =
            std::array::from_fn(|axis| columns[axis].map(|value| value * self.scale[axis]));
        world_to_clip[2][3] += self.depth_offset;
        Ok(ObjectTransforms {
            world_to_clip,
            // Normals use XYZ only. The scale must be uniform.
            normal_to_view: columns,
        })
    }
}

// The shader would give a stretched or skewed object the wrong colors.
fn check_world_view(world_view: &Matrix) -> Result<()> {
    let matrix = world_view.rows();
    if !matrix.iter().flatten().all(|value| value.abs() <= 1.0e6) {
        return Err(Error::new(
            "SimplePaint transforms must be finite and bounded.",
        ));
    }
    if matrix.map(|row| row[3]) != [0.0, 0.0, 0.0, 1.0] {
        return Err(Error::new(
            "SimplePaint supports affine object/view transforms and orthographic projection only.",
        ));
    }
    let dot = |a: usize, b: usize| -> f64 {
        (0..3)
            .map(|k| f64::from(matrix[a][k]) * f64::from(matrix[b][k]))
            .sum()
    };
    let length = dot(0, 0);
    let sizes = 1.0 / (1024.0 * 1024.0)..=1024.0 * 1024.0;
    if !(0..3).all(|row| {
        sizes.contains(&dot(row, row)) && (dot(row, row) - length).abs() <= 1.0e-5 * length
    }) {
        return Err(Error::new(
            "SimplePaint requires uniform scale in [1/1024,1024].",
        ));
    }
    if [(0, 1), (0, 2), (1, 2)]
        .iter()
        .any(|&(a, b)| dot(a, b).abs() > 1.0e-5 * length)
    {
        return Err(Error::new(
            "SimplePaint does not support sheared object/view transforms.",
        ));
    }
    Ok(())
}
