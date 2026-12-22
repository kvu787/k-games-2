// Matrices for row vectors: `a * b` applies `a` first.
//
// DirectXMath does the math, through matrix.cpp, so the results are exactly the same as cpp-demo's.

use std::ops::Mul;

// Has the layout of an XMMATRIX.
#[derive(Clone, Copy, Default)]
#[repr(C, align(16))]
pub struct Matrix(pub [[f32; 4]; 4]);

pub type Vector = [f32; 3];

// build.rs compiles matrix.cpp, and has it linked into the program.
unsafe extern "C" {
    safe fn matrix_scaling(x: f32, y: f32, z: f32, result: &mut Matrix);
    safe fn matrix_rotation_y(angle: f32, result: &mut Matrix);
    safe fn matrix_translation(x: f32, y: f32, z: f32, result: &mut Matrix);
    safe fn matrix_look_at_rh(eye: &Vector, target: &Vector, up: &Vector, result: &mut Matrix);
    safe fn matrix_multiply(a: &Matrix, b: &Matrix, result: &mut Matrix);
    safe fn matrix_transpose(matrix: &Matrix, result: &mut Matrix);
}

impl Matrix {
    // By the same amount in every direction.
    pub fn scaling(scale: f32) -> Self {
        Self::from_result(|result| matrix_scaling(scale, scale, scale, result))
    }

    // In radians.
    pub fn rotation_y(angle: f32) -> Self {
        Self::from_result(|result| matrix_rotation_y(angle, result))
    }

    pub fn translation([x, y, z]: Vector) -> Self {
        Self::from_result(|result| matrix_translation(x, y, z, result))
    }

    // The view of a right-handed camera at `eye` that looks at `target`.
    pub fn look_at_rh(eye: Vector, target: Vector, up: Vector) -> Self {
        Self::from_result(|result| matrix_look_at_rh(&eye, &target, &up, result))
    }

    pub fn transpose(&self) -> Self {
        Self::from_result(|result| matrix_transpose(self, result))
    }

    fn from_result(write: impl FnOnce(&mut Self)) -> Self {
        let mut result = Self::default();
        write(&mut result);
        result
    }
}

impl Mul for Matrix {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::from_result(|result| matrix_multiply(&self, &other, result))
    }
}
