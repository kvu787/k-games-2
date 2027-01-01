#pragma once

#include "Settings.h"
#include <filesystem>

// Reads the complete file model and validates it.
[[nodiscard]] Settings LoadSettings(const std::filesystem::path& path);
