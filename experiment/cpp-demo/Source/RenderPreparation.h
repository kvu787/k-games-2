#pragma once

#include "Settings.h"
#include "SimplePaint/Material.h"
#include <array>

// Produces GPU constants in Axles, Body, Cabin, Headlights, Wheels, Sphere order.
[[nodiscard]] std::array<SimplePaint::GpuMaterial, 6> CompilePaintMaterials(const Settings& settings);
