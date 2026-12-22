// Lets matrix.rs call DirectXMath, which is only C++ headers.

#include <DirectXMath.h>

using namespace DirectX;

extern "C" void matrix_scaling(float x, float y, float z, XMMATRIX& result)
{
    result = XMMatrixScaling(x, y, z);
}

extern "C" void matrix_rotation_y(float angle, XMMATRIX& result)
{
    result = XMMatrixRotationY(angle);
}

extern "C" void matrix_translation(float x, float y, float z, XMMATRIX& result)
{
    result = XMMatrixTranslation(x, y, z);
}

extern "C" void matrix_look_at_rh(
    const XMFLOAT3& eye, const XMFLOAT3& target, const XMFLOAT3& up, XMMATRIX& result)
{
    result = XMMatrixLookAtRH(XMLoadFloat3(&eye), XMLoadFloat3(&target), XMLoadFloat3(&up));
}

extern "C" void matrix_multiply(const XMMATRIX& a, const XMMATRIX& b, XMMATRIX& result)
{
    result = XMMatrixMultiply(a, b);
}

extern "C" void matrix_transpose(const XMMATRIX& matrix, XMMATRIX& result)
{
    result = XMMatrixTranspose(matrix);
}
