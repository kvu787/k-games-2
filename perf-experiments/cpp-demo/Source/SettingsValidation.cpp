#include "SettingsValidation.h"
#include "PaintParameters.h"

#include <format>
#include <stdexcept>
#include <string_view>

namespace
{
void RequireRange(std::int32_t value, std::int32_t minimum, std::int32_t maximum, std::string_view name)
{
    if (value < minimum || value > maximum)
        throw std::invalid_argument(std::format("{}: expected an integer in [{}, {}].", name, minimum, maximum));
}

void ValidatePaint(const Settings::Paint& paint, std::string_view name)
{
    if (paint.BaseColor.size() != 3)
        throw std::invalid_argument(std::format("{}.BaseColor: expected exactly three RGB channels.", name));
    try { SimplePaint::ValidateParameters(ToPaintParameters(paint)); }
    catch (const std::invalid_argument& error)
    {
        throw std::invalid_argument(std::format("{}: {}", name, error.what()));
    }
}
}

void ValidateSettings(const Settings& settings)
{
    RequireRange(settings.Sphere.UResolution, 3, 512, "Sphere.UResolution");
    RequireRange(settings.Sphere.VResolution, 2, 512, "Sphere.VResolution");
    ValidatePaint(settings.SimplePaintShader_Axles, "SimplePaintShader_Axles");
    ValidatePaint(settings.SimplePaintShader_Body, "SimplePaintShader_Body");
    ValidatePaint(settings.SimplePaintShader_Cabin, "SimplePaintShader_Cabin");
    ValidatePaint(settings.SimplePaintShader_Headlights, "SimplePaintShader_Headlights");
    ValidatePaint(settings.SimplePaintShader_Wheels, "SimplePaintShader_Wheels");
    ValidatePaint(settings.SimplePaintShader_Sphere, "SimplePaintShader_Sphere");
}
