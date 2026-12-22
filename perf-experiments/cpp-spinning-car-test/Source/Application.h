#pragma once

#include "Renderer.h"

#include <Windows.h>

class Application final
{
public:
    ~Application();

    int Run(HINSTANCE instance, int showCommand, const Settings& settings);

private:
    static LRESULT CALLBACK WindowProcedure(HWND window, UINT message, WPARAM wParam, LPARAM lParam);
    LRESULT HandleMessage(HWND window, UINT message, WPARAM wParam, LPARAM lParam);

    bool ServiceMessages();
    void CreateMainWindow(HINSTANCE instance);
    void UpdateWindowTitle() const;

    static constexpr wchar_t WindowClassName[] = L"CppSpinningCarTestWindow";

    HWND m_window = nullptr;
    Renderer m_renderer;
    bool m_minimized = false;
    bool m_quit = false;
    int m_exitCode = 0;
};
