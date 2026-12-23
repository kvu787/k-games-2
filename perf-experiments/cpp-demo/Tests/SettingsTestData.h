#pragma once

#include "Settings.h"

// Explicit inputs for tests, independent of the shipped configuration.
inline Settings MakeTestSettings()
{
    const Settings::Paint paint{
        .BaseColor = {.2, .4, .6}, .Brightness = .5, .Shift = 0,
        .RotationDegrees = 0, .DarkPoint = .1, .LightPoint = .9};
    return {
        .SimplePaintShader_Axles = paint,
        .SimplePaintShader_Body = paint,
        .SimplePaintShader_Cabin = paint,
        .SimplePaintShader_Headlights = paint,
        .SimplePaintShader_Wheels = paint,
        .SimplePaintShader_Sphere = paint,
        .Sphere = {.UResolution = 16, .VResolution = 8},
    };
}
