// Matrices for row vectors: `a * b` applies `a` first.
//
// The math is in direct_x_math.rs. This makes it look like the rest of the program.

use std::ops::Mul;

use crate::direct_x_math::{
    XMMATRIX, XMMatrixLookAtRH, XMMatrixMultiply, XMMatrixRotationY, XMMatrixScaling,
    XMMatrixTranslation, XMMatrixTranspose, XMStoreFloat4x4, XMVectorSet,
};

#[derive(Clone, Copy)]
pub struct Matrix(XMMATRIX);

pub type Vector = [f32; 3];

impl Matrix {
    // By the same amount in every direction.
    pub fn scaling(scale: f32) -> Self {
        Self(XMMatrixScaling(scale, scale, scale))
    }

    // In radians.
    pub fn rotation_y(angle: f32) -> Self {
        Self(XMMatrixRotationY(angle))
    }

    pub fn translation([x, y, z]: Vector) -> Self {
        Self(XMMatrixTranslation(x, y, z))
    }

    // The view of a right-handed camera at `eye` that looks at `target`.
    pub fn look_at_rh(eye: Vector, target: Vector, up: Vector) -> Self {
        let [eye, target, up] = [eye, target, up].map(|[x, y, z]| XMVectorSet(x, y, z, 0.0));
        Self(XMMatrixLookAtRH(eye, target, up))
    }

    pub fn transpose(&self) -> Self {
        Self(XMMatrixTranspose(self.0))
    }

    pub fn rows(&self) -> [[f32; 4]; 4] {
        let mut rows = [[0.0; 4]; 4];
        XMStoreFloat4x4(&mut rows, self.0);
        rows
    }
}

impl Mul for Matrix {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self(XMMatrixMultiply(self.0, other.0))
    }
}
