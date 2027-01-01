#include "RenderPreparation.h"
#include "SettingsValidation.h"
#include "PaintParameters.h"

std::array<SimplePaint::GpuMaterial, 6> CompilePaintMaterials(const Settings& settings)
{
    // Also protects direct C++ callers, independently of how settings were loaded.
    ValidateSettings(settings);
    const auto compile = [](const Settings::Paint& paint) {
        return SimplePaint::Material::Compile(ToPaintParameters(paint)).Constants();
    };
    return {
        compile(settings.SimplePaintShader_Axles), compile(settings.SimplePaintShader_Body),
        compile(settings.SimplePaintShader_Cabin), compile(settings.SimplePaintShader_Headlights),
        compile(settings.SimplePaintShader_Wheels), compile(settings.SimplePaintShader_Sphere),
    };
}
