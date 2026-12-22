// Matrices for row vectors, like DirectXMath's: `multiply(a, b)` applies `a` first.

pub type Matrix = [[f32; 4]; 4];
pub type Vector = [f32; 3];

pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..4).map(|k| a[row][k] * b[k][column]).sum())
    })
}

// Scales by the same amount in every direction, then turns around the Y axis, then moves.
pub fn scale_rotate_y_translate(scale: f32, angle: f32, translation: Vector) -> Matrix {
    let (sin, cos) = angle.sin_cos();
    let [x, y, z] = translation;
    [
        [scale * cos, 0.0, scale * -sin, 0.0],
        [0.0, scale, 0.0, 0.0],
        [scale * sin, 0.0, scale * cos, 0.0],
        [x, y, z, 1.0],
    ]
}

// The view of a right-handed camera at `eye` that looks at the origin, with +Y up.
pub fn look_at_origin(eye: Vector) -> Matrix {
    let backward = normalize(eye);
    let right = normalize(cross([0.0, 1.0, 0.0], backward));
    let up = cross(backward, right);
    let axes = [right, up, backward];

    let mut view = [[0.0; 4]; 4];
    for (column, axis) in axes.into_iter().enumerate() {
        for row in 0..3 {
            view[row][column] = axis[row];
        }
        view[3][column] = -dot(axis, eye);
    }
    view[3][3] = 1.0;
    view
}

fn dot(a: Vector, b: Vector) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(vector: Vector) -> Vector {
    let length = dot(vector, vector).sqrt();
    vector.map(|component| component / length)
}
