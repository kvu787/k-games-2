use std::f32::consts::PI;

use crate::mesh::{Mesh, vertex};

// A sphere of radius 1. `u_resolution` is the number of vertices around each ring, and
// `v_resolution` the number of bands from pole to pole. Settings have checked both.
pub fn generate(u_resolution: u32, v_resolution: u32, material: u32) -> Mesh {
    let on_sphere = |position: [f32; 3]| vertex(position, position, material);

    let mut vertices = vec![on_sphere([0.0, 1.0, 0.0])];
    for v in 1..v_resolution {
        let latitude = PI * v as f32 / v_resolution as f32;
        for u in 0..u_resolution {
            let longitude = 2.0 * PI * u as f32 / u_resolution as f32;
            vertices.push(on_sphere([
                latitude.sin() * longitude.cos(),
                latitude.cos(),
                latitude.sin() * longitude.sin(),
            ]));
        }
    }
    let bottom = vertices.len() as u32;
    vertices.push(on_sphere([0.0, -1.0, 0.0]));

    // Wraps around without duplicating the seam. Separate fans at the poles avoid triangles without
    // an area.
    let mut indices = Vec::new();
    for u in 0..u_resolution {
        let next = (u + 1) % u_resolution;
        indices.extend([0, 1 + next, 1 + u]);
        for v in 0..v_resolution - 2 {
            let a = 1 + v * u_resolution + u;
            let b = 1 + v * u_resolution + next;
            let c = a + u_resolution;
            let d = b + u_resolution;
            indices.extend([a, b, c, b, d, c]);
        }
        let last_ring = 1 + (v_resolution - 2) * u_resolution;
        indices.extend([bottom, last_ring + u, last_ring + next]);
    }
    Mesh { vertices, indices }
}
