#include "Application.h"

#include <cstdint>
#include <cwchar>
#include <stdexcept>

Application::~Application()
{
    if (m_window != nullptr && IsWindow(m_window))
    {
        SetWindowLongPtrW(m_window, GWLP_USERDATA, 0);
        DestroyWindow(m_window);
    }
    m_window = nullptr;
}

int Application::Run(HINSTANCE instance, const int showCommand, const Settings& settings)
{
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    CreateMainWindow(instance);

    RECT clientRectangle{};
    if (!GetClientRect(m_window, &clientRectangle))
    {
        throw std::runtime_error("GetClientRect failed while initializing the renderer.");
    }

    m_renderer.Initialize(
        m_window,
        static_cast<std::uint32_t>(clientRectangle.right - clientRectangle.left),
        static_cast<std::uint32_t>(clientRectangle.bottom - clientRectangle.top),
        settings);
    UpdateWindowTitle();

    ShowWindow(m_window, showCommand);
    UpdateWindow(m_window);

    while (!m_quit)
    {
        ServiceMessages();
        if (m_quit)
        {
            break;
        }
        if (m_minimized)
        {
            MsgWaitForMultipleObjectsEx(0, nullptr, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            continue;
        }
        if (m_renderer.PrepareFrame([this] { return ServiceMessages(); }))
        {
            m_renderer.Render();
        }
    }

    return m_exitCode;
}

bool Application::ServiceMessages()
{
    MSG message{};
    // Drain all pending messages before continuing frame preparation.
    while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE))
    {
        if (message.message == WM_QUIT)
        {
            m_quit = true;
            m_exitCode = static_cast<int>(message.wParam);
            break;
        }
        TranslateMessage(&message);
        DispatchMessageW(&message);
        if (m_window == nullptr) break;
    }
    return !m_quit && m_window != nullptr && !m_minimized;
}

void Application::CreateMainWindow(HINSTANCE instance)
{
    WNDCLASSEXW windowClass{
        .cbSize = sizeof(windowClass),
        .style = CS_HREDRAW | CS_VREDRAW,
        .lpfnWndProc = WindowProcedure,
        .hInstance = instance,
        .hCursor = LoadCursorW(nullptr, IDC_ARROW),
        .lpszClassName = WindowClassName,
    };
    if (RegisterClassExW(&windowClass) == 0)
    {
        throw std::runtime_error("RegisterClassExW failed.");
    }

    // The app always runs in borderless fullscreen on the primary display, whose top left corner is (0, 0).
    MONITORINFO monitorInfo{.cbSize = sizeof(MONITORINFO)};
    if (!GetMonitorInfoW(MonitorFromPoint(POINT{0, 0}, MONITOR_DEFAULTTOPRIMARY), &monitorInfo))
    {
        throw std::runtime_error("GetMonitorInfoW failed for the primary display.");
    }

    const RECT& monitor = monitorInfo.rcMonitor;
    m_window = CreateWindowExW(
        0,
        WindowClassName,
        L"cpp-spinning-car-test",
        WS_POPUP,
        monitor.left,
        monitor.top,
        monitor.right - monitor.left,
        monitor.bottom - monitor.top,
        nullptr,
        nullptr,
        instance,
        this);
    if (m_window == nullptr)
    {
        throw std::runtime_error("CreateWindowExW failed.");
    }
}

LRESULT CALLBACK Application::WindowProcedure(
    HWND window,
    const UINT message,
    const WPARAM wParam,
    const LPARAM lParam)
{
    Application* application = reinterpret_cast<Application*>(GetWindowLongPtrW(window, GWLP_USERDATA));
    if (message == WM_NCCREATE)
    {
        const auto* creation = reinterpret_cast<const CREATESTRUCTW*>(lParam);
        application = static_cast<Application*>(creation->lpCreateParams);
        SetWindowLongPtrW(window, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(application));
    }

    if (application != nullptr)
    {
        return application->HandleMessage(window, message, wParam, lParam);
    }
    return DefWindowProcW(window, message, wParam, lParam);
}

LRESULT Application::HandleMessage(
    HWND window,
    const UINT message,
    const WPARAM wParam,
    const LPARAM lParam)
{
    switch (message)
    {
    case WM_CLOSE:
        DestroyWindow(window);
        return 0;

    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;

    case WM_NCDESTROY:
        SetWindowLongPtrW(window, GWLP_USERDATA, 0);
        m_window = nullptr;
        return DefWindowProcW(window, message, wParam, lParam);

    case WM_ERASEBKGND:
        return 1;

    case WM_SIZE:
        m_minimized = wParam == SIZE_MINIMIZED;
        return 0;

    case WM_DPICHANGED:
        // Not the suggested size, which wouldn't cover the display.
        return 0;

    case WM_KEYDOWN:
        if ((lParam & (1LL << 30)) != 0)
        {
            return 0;
        }

        if (wParam == VK_ESCAPE)
        {
            DestroyWindow(window);
            return 0;
        }
        if (wParam == 'S')
        {
            m_renderer.SetStationaryCarEnabled(!m_renderer.IsStationaryCarEnabled());
            UpdateWindowTitle();
            return 0;
        }
        break;

    default:
        break;
    }

    return DefWindowProcW(window, message, wParam, lParam);
}

void Application::UpdateWindowTitle() const
{
    const wchar_t* carState = m_renderer.IsStationaryCarEnabled() ? L"Stationary" : L"Animated";
    wchar_t title[512]{};
    swprintf_s(
        title,
        L"cpp-spinning-car-test | Car: %s | S: stationary car  Esc: quit",
        carState);
    SetWindowTextW(m_window, title);
}
