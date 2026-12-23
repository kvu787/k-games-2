// The parts of DirectXMath that this program needs, ported from version 3.22, commit d963956, of
// https://github.com/microsoft/DirectXMath.
//
// Copyright (c) Microsoft Corporation. Licensed under the MIT License, which is in
// DirectXMath-LICENSE.txt.
//
// Everything has the name, the steps and the order that it has in DirectXMath, so that the two can be
// compared side by side. Of the versions that DirectXMath has of a function, this has the one for
// SSE2, which every x64 CPU has, and which C++ compilers use unless they're told otherwise.
//
// Apart from what the comments below say, these are the differences:
//
// - XMFLOAT4X4 is an array, and constants that are XMVECTORI32 there are XMVECTORU32 here.
// - Nothing checks for null pointers, because references can't be null.
// - XMScalarSinCos turns a float that's too big for an i32 into the closest one, which C++ leaves
//   undefined. That takes an angle of more than 2 billion turns.

#![allow(non_snake_case, non_upper_case_globals)]
#![allow(clippy::upper_case_acronyms)]
// DirectXMath writes its constants with more digits than an f32 has.
#![allow(clippy::approx_constant, clippy::excessive_precision)]

use std::arch::x86_64::{__m128, _mm_storeu_ps};

// ---- CPU instructions ----

// Without this, everything that calls these would need `unsafe`, or
// `#[target_feature(enable = "sse2")]`, which would make matrix.rs need `unsafe` instead.
macro_rules! sse2 {
    ($(fn $name:ident$(<const $constant:ident: i32>)?($($input:ident: $type:ty),*) -> $output:ty;)*) => {
        $(fn $name$(<const $constant: i32>)?($($input: $type),*) -> $output {
            // SAFETY: Every x64 CPU has SSE2.
            unsafe { std::arch::x86_64::$name$(::<$constant>)?($($input),*) }
        })*
    };
}

sse2! {
    fn _mm_add_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_add_ss(a: __m128, b: __m128) -> __m128;
    fn _mm_and_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_andnot_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_cmpeq_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_cmpneq_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_div_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_movemask_ps(a: __m128) -> i32;
    fn _mm_mul_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_or_ps(a: __m128, b: __m128) -> __m128;
    fn _mm_set_ps(a: f32, b: f32, c: f32, d: f32) -> __m128;
    fn _mm_set_ss(a: f32) -> __m128;
    fn _mm_setzero_ps() -> __m128;
    fn _mm_shuffle_ps<const MASK: i32>(a: __m128, b: __m128) -> __m128;
    fn _mm_sqrt_ps(a: __m128) -> __m128;
    fn _mm_sub_ps(a: __m128, b: __m128) -> __m128;
}

// The C++ compiler's macro. Rust's isn't stable.
const fn _MM_SHUFFLE(fp3: i32, fp2: i32, fp1: i32, fp0: i32) -> i32 {
    (fp3 << 6) | (fp2 << 4) | (fp1 << 2) | fp0
}

// ---- DirectXMath.h ----

const XM_PI: f32 = 3.141592654;
const XM_2PI: f32 = 6.283185307;
const XM_1DIV2PI: f32 = 0.159154943;
const XM_PIDIV2: f32 = 1.570796327;

const XM_SELECT_0: u32 = 0x00000000;
const XM_SELECT_1: u32 = 0xFFFFFFFF;

pub type XMVECTOR = __m128;

#[derive(Clone, Copy)]
pub struct XMMATRIX {
    pub r: [XMVECTOR; 4],
}

pub type XMFLOAT4X4 = [[f32; 4]; 4];

const g_XMIdentityR0: XMVECTOR = XMVECTORF32([1.0, 0.0, 0.0, 0.0]);
const g_XMIdentityR1: XMVECTOR = XMVECTORF32([0.0, 1.0, 0.0, 0.0]);
const g_XMIdentityR2: XMVECTOR = XMVECTORF32([0.0, 0.0, 1.0, 0.0]);
const g_XMIdentityR3: XMVECTOR = XMVECTORF32([0.0, 0.0, 0.0, 1.0]);
const g_XMMask3: XMVECTOR = XMVECTORU32([0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000]);
const g_XMInfinity: XMVECTOR = XMVECTORU32([0x7F800000; 4]);
const g_XMQNaN: XMVECTOR = XMVECTORU32([0x7FC00000; 4]);
const g_XMAbsMask: XMVECTOR = XMVECTORU32([0x7FFFFFFF; 4]);
const g_XMNegateZ: XMVECTOR = XMVECTORF32([1.0, 1.0, -1.0, 1.0]);
const g_XMSelect1110: XMVECTOR = XMVECTORU32([XM_SELECT_1, XM_SELECT_1, XM_SELECT_1, XM_SELECT_0]);

const fn XMVECTORF32(f: [f32; 4]) -> XMVECTOR {
    // SAFETY: Both are four 32-bit values, and any bits are valid.
    unsafe { std::mem::transmute::<[f32; 4], XMVECTOR>(f) }
}

const fn XMVECTORU32(u: [u32; 4]) -> XMVECTOR {
    // SAFETY: Both are four 32-bit values, and any bits are valid.
    unsafe { std::mem::transmute::<[u32; 4], XMVECTOR>(u) }
}

fn XM_PERMUTE_PS<const C: i32>(v: XMVECTOR) -> XMVECTOR {
    _mm_shuffle_ps::<C>(v, v)
}

fn XM_FNMADD_PS(a: XMVECTOR, b: XMVECTOR, c: XMVECTOR) -> XMVECTOR {
    _mm_sub_ps(c, _mm_mul_ps(a, b))
}

// ---- DirectXMathConvert.inl ----

pub fn XMStoreFloat4x4(pDestination: &mut XMFLOAT4X4, M: XMMATRIX) {
    // SAFETY: Each store writes the four values of one row, and doesn't need alignment.
    unsafe {
        _mm_storeu_ps(pDestination[0].as_mut_ptr(), M.r[0]);
        _mm_storeu_ps(pDestination[1].as_mut_ptr(), M.r[1]);
        _mm_storeu_ps(pDestination[2].as_mut_ptr(), M.r[2]);
        _mm_storeu_ps(pDestination[3].as_mut_ptr(), M.r[3]);
    }
}

// ---- DirectXMathVector.inl ----

fn XMVectorZero() -> XMVECTOR {
    _mm_setzero_ps()
}

pub fn XMVectorSet(x: f32, y: f32, z: f32, w: f32) -> XMVECTOR {
    _mm_set_ps(w, z, y, x)
}

fn XMVectorSelect(V1: XMVECTOR, V2: XMVECTOR, Control: XMVECTOR) -> XMVECTOR {
    let vTemp1 = _mm_andnot_ps(Control, V1);
    let vTemp2 = _mm_and_ps(V2, Control);
    _mm_or_ps(vTemp1, vTemp2)
}

fn XMVectorNegate(V: XMVECTOR) -> XMVECTOR {
    let Z = _mm_setzero_ps();

    _mm_sub_ps(Z, V)
}

fn XMVectorSubtract(V1: XMVECTOR, V2: XMVECTOR) -> XMVECTOR {
    _mm_sub_ps(V1, V2)
}

fn XMVector3Equal(V1: XMVECTOR, V2: XMVECTOR) -> bool {
    let vTemp = _mm_cmpeq_ps(V1, V2);
    (_mm_movemask_ps(vTemp) & 7) == 7
}

fn XMVector3IsInfinite(V: XMVECTOR) -> bool {
    // Mask off the sign bit
    let vTemp = _mm_and_ps(V, g_XMAbsMask);
    // Compare to infinity
    let vTemp = _mm_cmpeq_ps(vTemp, g_XMInfinity);
    // If x,y or z are infinity, the signs are true.
    (_mm_movemask_ps(vTemp) & 7) != 0
}

fn XMVector3Dot(V1: XMVECTOR, V2: XMVECTOR) -> XMVECTOR {
    // Perform the dot product
    let mut vDot = _mm_mul_ps(V1, V2);
    // x=Dot.vector4_f32[1], y=Dot.vector4_f32[2]
    let mut vTemp = XM_PERMUTE_PS::<{ _MM_SHUFFLE(2, 1, 2, 1) }>(vDot);
    // Result.vector4_f32[0] = x+y
    vDot = _mm_add_ss(vDot, vTemp);
    // x=Dot.vector4_f32[2]
    vTemp = XM_PERMUTE_PS::<{ _MM_SHUFFLE(1, 1, 1, 1) }>(vTemp);
    // Result.vector4_f32[0] = (x+y)+z
    vDot = _mm_add_ss(vDot, vTemp);
    // Splat x
    XM_PERMUTE_PS::<{ _MM_SHUFFLE(0, 0, 0, 0) }>(vDot)
}

fn XMVector3Cross(V1: XMVECTOR, V2: XMVECTOR) -> XMVECTOR {
    // y1,z1,x1,w1
    let mut vTemp1 = XM_PERMUTE_PS::<{ _MM_SHUFFLE(3, 0, 2, 1) }>(V1);
    // z2,x2,y2,w2
    let mut vTemp2 = XM_PERMUTE_PS::<{ _MM_SHUFFLE(3, 1, 0, 2) }>(V2);
    // Perform the left operation
    let mut vResult = _mm_mul_ps(vTemp1, vTemp2);
    // z1,x1,y1,w1
    vTemp1 = XM_PERMUTE_PS::<{ _MM_SHUFFLE(3, 0, 2, 1) }>(vTemp1);
    // y2,z2,x2,w2
    vTemp2 = XM_PERMUTE_PS::<{ _MM_SHUFFLE(3, 1, 0, 2) }>(vTemp2);
    // Perform the right operation
    vResult = XM_FNMADD_PS(vTemp1, vTemp2, vResult);
    // Set w to zero
    _mm_and_ps(vResult, g_XMMask3)
}

fn XMVector3Normalize(V: XMVECTOR) -> XMVECTOR {
    // Perform the dot product on x,y and z only
    let mut vLengthSq = _mm_mul_ps(V, V);
    let mut vTemp = XM_PERMUTE_PS::<{ _MM_SHUFFLE(2, 1, 2, 1) }>(vLengthSq);
    vLengthSq = _mm_add_ss(vLengthSq, vTemp);
    vTemp = XM_PERMUTE_PS::<{ _MM_SHUFFLE(1, 1, 1, 1) }>(vTemp);
    vLengthSq = _mm_add_ss(vLengthSq, vTemp);
    vLengthSq = XM_PERMUTE_PS::<{ _MM_SHUFFLE(0, 0, 0, 0) }>(vLengthSq);
    // Prepare for the division
    let mut vResult = _mm_sqrt_ps(vLengthSq);
    // Create zero with a single instruction
    let mut vZeroMask = _mm_setzero_ps();
    // Test for a divide by zero (Must be FP to detect -0.0)
    vZeroMask = _mm_cmpneq_ps(vZeroMask, vResult);
    // Failsafe on zero (Or epsilon) length planes
    // If the length is infinity, set the elements to zero
    vLengthSq = _mm_cmpneq_ps(vLengthSq, g_XMInfinity);
    // Divide to perform the normalization
    vResult = _mm_div_ps(V, vResult);
    // Any that are infinity, set to zero
    vResult = _mm_and_ps(vResult, vZeroMask);
    // Select qnan or result based on infinite length
    let vTemp1 = _mm_andnot_ps(vLengthSq, g_XMQNaN);
    let vTemp2 = _mm_and_ps(vResult, vLengthSq);
    _mm_or_ps(vTemp1, vTemp2)
}

// ---- DirectXMathMatrix.inl ----

pub fn XMMatrixMultiply(M1: XMMATRIX, M2: XMMATRIX) -> XMMATRIX {
    // DirectXMath repeats this for each row.
    let row = |mut vW: XMVECTOR| {
        // Splat the component X,Y,Z then W
        let mut vX = XM_PERMUTE_PS::<{ _MM_SHUFFLE(0, 0, 0, 0) }>(vW);
        let mut vY = XM_PERMUTE_PS::<{ _MM_SHUFFLE(1, 1, 1, 1) }>(vW);
        let mut vZ = XM_PERMUTE_PS::<{ _MM_SHUFFLE(2, 2, 2, 2) }>(vW);
        vW = XM_PERMUTE_PS::<{ _MM_SHUFFLE(3, 3, 3, 3) }>(vW);
        // Perform the operation on the row
        vX = _mm_mul_ps(vX, M2.r[0]);
        vY = _mm_mul_ps(vY, M2.r[1]);
        vZ = _mm_mul_ps(vZ, M2.r[2]);
        vW = _mm_mul_ps(vW, M2.r[3]);
        // Perform a binary add to reduce cumulative errors
        vX = _mm_add_ps(vX, vZ);
        vY = _mm_add_ps(vY, vW);
        _mm_add_ps(vX, vY)
    };
    XMMATRIX {
        r: [row(M1.r[0]), row(M1.r[1]), row(M1.r[2]), row(M1.r[3])],
    }
}

pub fn XMMatrixTranspose(M: XMMATRIX) -> XMMATRIX {
    // x.x,x.y,y.x,y.y
    let vTemp1 = _mm_shuffle_ps::<{ _MM_SHUFFLE(1, 0, 1, 0) }>(M.r[0], M.r[1]);
    // x.z,x.w,y.z,y.w
    let vTemp3 = _mm_shuffle_ps::<{ _MM_SHUFFLE(3, 2, 3, 2) }>(M.r[0], M.r[1]);
    // z.x,z.y,w.x,w.y
    let vTemp2 = _mm_shuffle_ps::<{ _MM_SHUFFLE(1, 0, 1, 0) }>(M.r[2], M.r[3]);
    // z.z,z.w,w.z,w.w
    let vTemp4 = _mm_shuffle_ps::<{ _MM_SHUFFLE(3, 2, 3, 2) }>(M.r[2], M.r[3]);

    XMMATRIX {
        r: [
            // x.x,y.x,z.x,w.x
            _mm_shuffle_ps::<{ _MM_SHUFFLE(2, 0, 2, 0) }>(vTemp1, vTemp2),
            // x.y,y.y,z.y,w.y
            _mm_shuffle_ps::<{ _MM_SHUFFLE(3, 1, 3, 1) }>(vTemp1, vTemp2),
            // x.z,y.z,z.z,w.z
            _mm_shuffle_ps::<{ _MM_SHUFFLE(2, 0, 2, 0) }>(vTemp3, vTemp4),
            // x.w,y.w,z.w,w.w
            _mm_shuffle_ps::<{ _MM_SHUFFLE(3, 1, 3, 1) }>(vTemp3, vTemp4),
        ],
    }
}

pub fn XMMatrixTranslation(OffsetX: f32, OffsetY: f32, OffsetZ: f32) -> XMMATRIX {
    XMMATRIX {
        r: [
            g_XMIdentityR0,
            g_XMIdentityR1,
            g_XMIdentityR2,
            XMVectorSet(OffsetX, OffsetY, OffsetZ, 1.0),
        ],
    }
}

pub fn XMMatrixScaling(ScaleX: f32, ScaleY: f32, ScaleZ: f32) -> XMMATRIX {
    XMMATRIX {
        r: [
            _mm_set_ps(0.0, 0.0, 0.0, ScaleX),
            _mm_set_ps(0.0, 0.0, ScaleY, 0.0),
            _mm_set_ps(0.0, ScaleZ, 0.0, 0.0),
            g_XMIdentityR3,
        ],
    }
}

pub fn XMMatrixRotationY(Angle: f32) -> XMMATRIX {
    let (SinAngle, CosAngle) = XMScalarSinCos(Angle);

    let mut vSin = _mm_set_ss(SinAngle);
    let vCos = _mm_set_ss(CosAngle);
    // x = sin,y = 0,z = cos, w = 0
    vSin = _mm_shuffle_ps::<{ _MM_SHUFFLE(3, 0, 3, 0) }>(vSin, vCos);
    let r2 = vSin;
    // x = cos,y = 0,z = sin, w = 0
    vSin = XM_PERMUTE_PS::<{ _MM_SHUFFLE(3, 0, 1, 2) }>(vSin);
    // x = cos,y = 0,z = -sin, w = 0
    vSin = _mm_mul_ps(vSin, g_XMNegateZ);
    XMMATRIX {
        r: [vSin, g_XMIdentityR1, r2, g_XMIdentityR3],
    }
}

pub fn XMMatrixLookAtRH(
    EyePosition: XMVECTOR,
    FocusPosition: XMVECTOR,
    UpDirection: XMVECTOR,
) -> XMMATRIX {
    let NegEyeDirection = XMVectorSubtract(EyePosition, FocusPosition);
    XMMatrixLookToLH(EyePosition, NegEyeDirection, UpDirection)
}

fn XMMatrixLookToLH(
    EyePosition: XMVECTOR,
    EyeDirection: XMVECTOR,
    UpDirection: XMVECTOR,
) -> XMMATRIX {
    debug_assert!(!XMVector3Equal(EyeDirection, XMVectorZero()));
    debug_assert!(!XMVector3IsInfinite(EyeDirection));
    debug_assert!(!XMVector3Equal(UpDirection, XMVectorZero()));
    debug_assert!(!XMVector3IsInfinite(UpDirection));

    let R2 = XMVector3Normalize(EyeDirection);

    let mut R0 = XMVector3Cross(UpDirection, R2);
    R0 = XMVector3Normalize(R0);

    let R1 = XMVector3Cross(R2, R0);

    let NegEyePosition = XMVectorNegate(EyePosition);

    let D0 = XMVector3Dot(R0, NegEyePosition);
    let D1 = XMVector3Dot(R1, NegEyePosition);
    let D2 = XMVector3Dot(R2, NegEyePosition);

    let M = XMMATRIX {
        r: [
            XMVectorSelect(D0, R0, g_XMSelect1110),
            XMVectorSelect(D1, R1, g_XMSelect1110),
            XMVectorSelect(D2, R2, g_XMSelect1110),
            g_XMIdentityR3,
        ],
    };

    XMMatrixTranspose(M)
}

// ---- DirectXMathMisc.inl ----

// Returns the sine and the cosine, which DirectXMath writes through pointers.
fn XMScalarSinCos(Value: f32) -> (f32, f32) {
    // Map Value to y in [-pi,pi], x = 2*pi*quotient + remainder.
    let mut quotient = XM_1DIV2PI * Value;
    if Value >= 0.0 {
        quotient = (quotient + 0.5) as i32 as f32;
    } else {
        quotient = (quotient - 0.5) as i32 as f32;
    }
    let mut y = Value - XM_2PI * quotient;

    // Map y to [-pi/2,pi/2] with sin(y) = sin(Value).
    let sign;
    if y > XM_PIDIV2 {
        y = XM_PI - y;
        sign = -1.0;
    } else if y < -XM_PIDIV2 {
        y = -XM_PI - y;
        sign = -1.0;
    } else {
        sign = 1.0;
    }

    let y2 = y * y;

    // 11-degree minimax approximation
    let sin =
        (((((-2.3889859e-08 * y2 + 2.7525562e-06) * y2 - 0.00019840874) * y2 + 0.0083333310) * y2
            - 0.16666667)
            * y2
            + 1.0)
            * y;

    // 10-degree minimax approximation
    let p = ((((-2.6051615e-07 * y2 + 2.4760495e-05) * y2 - 0.0013888378) * y2 + 0.041666638) * y2
        - 0.5)
        * y2
        + 1.0;
    let cos = sign * p;

    (sin, cos)
}
