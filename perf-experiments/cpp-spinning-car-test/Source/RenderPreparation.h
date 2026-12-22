#pragma once

#include "Settings.h"
#include "SimplePaint/Material.h"
#include <array>
#include <cstdint>

enum class WaitStrategy { Event, Spin };

// How frames are queued and presented, for the lowest input latency.
struct ResolvedRenderPipeline
{
    std::uint32_t maxGpuFramesInFlight = 1;
    std::uint32_t maxPresentLatency = 1;
    bool waitForPresentation = true;
    std::uint32_t backBufferCount = 2;
    bool allowTearing = true;
    WaitStrategy waitStrategy = WaitStrategy::Spin;
};

// Produces GPU constants in Axles, Body, Cabin, Headlights, Wheels, Sphere order.
[[nodiscard]] std::array<SimplePaint::GpuMaterial, 6> CompilePaintMaterials(const Settings& settings);
