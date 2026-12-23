// The vertex format that the car and the sphere share.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub material: u32,
}

const _: () = assert!(size_of::<Vertex>() == 28);

pub const fn vertex(position: [f32; 3], normal: [f32; 3], material: u32) -> Vertex {
    Vertex {
        position,
        normal,
        material,
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}
