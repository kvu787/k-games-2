#include "SettingsTestData.h"
#include "Application.h"
#include <atomic>
#include <chrono>
#include <iostream>
#include <stdexcept>
#include <string>
#include <thread>

int main()
{
    const DWORD uiThread = GetCurrentThreadId();
    std::atomic<bool> done = false;
    std::string failure;
    std::jthread driver([&] {
        HWND window = nullptr;
        auto wait = [&](const auto& predicate) {
            const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(5);
            while (!done && std::chrono::steady_clock::now() < deadline)
            {
                if (predicate()) return true;
                // Test-driver synchronization only; the application has no FPS timer.
                std::this_thread::sleep_for(std::chrono::milliseconds(5));
            }
            return false;
        };
        auto titleContains = [&](const wchar_t* text) {
            wchar_t title[1024]{};
            GetWindowTextW(window, title, 1024);
            return std::wstring_view(title).find(text) != std::wstring_view::npos;
        };
        auto isFullscreen = [&] {
            MONITORINFO monitor{.cbSize = sizeof(MONITORINFO)};
            RECT rectangle{};
            const LONG_PTR style = GetWindowLongPtrW(window, GWL_STYLE);
            return GetMonitorInfoW(MonitorFromPoint(POINT{0, 0}, MONITOR_DEFAULTTOPRIMARY), &monitor) &&
                GetWindowRect(window, &rectangle) && EqualRect(&rectangle, &monitor.rcMonitor) &&
                (style & WS_POPUP) != 0 && (style & (WS_CAPTION | WS_THICKFRAME)) == 0;
        };
        try
        {
            if (!wait([&] { EnumThreadWindows(uiThread, [](HWND candidate, LPARAM target) -> BOOL {
                    wchar_t name[128]{};
                    GetClassNameW(candidate, name, 128);
                    if (std::wstring_view(name) != L"CppSpinningCarTestWindow") return TRUE;
                    *reinterpret_cast<HWND*>(target) = candidate;
                    return FALSE;
                }, reinterpret_cast<LPARAM>(&window));
                return window && titleContains(L"Car: Animated"); }))
                throw std::runtime_error("Application did not start");
            if (!isFullscreen()) throw std::runtime_error("Application did not start in fullscreen");
            SendMessageW(window, WM_KEYDOWN, VK_F11, 0);
            if (!isFullscreen()) throw std::runtime_error("F11 left fullscreen");
            RECT suggested{.left = 100, .top = 100, .right = 1380, .bottom = 820};
            SendMessageW(window, WM_DPICHANGED, MAKEWPARAM(96, 96), reinterpret_cast<LPARAM>(&suggested));
            if (!isFullscreen()) throw std::runtime_error("A change of display scaling left fullscreen");
            ShowWindowAsync(window, SW_MINIMIZE);
            if (!wait([&] { return IsIconic(window) != FALSE; })) throw std::runtime_error("Minimize failed");
            ShowWindowAsync(window, SW_RESTORE);
            if (!wait([&] { return IsIconic(window) == FALSE; })) throw std::runtime_error("Restore failed");
            if (!wait(isFullscreen)) throw std::runtime_error("Restoring the window left fullscreen");
            PostMessageW(window, WM_CLOSE, 0, 0);
        }
        catch (const std::exception& e)
        {
            failure = e.what();
            PostThreadMessageW(uiThread, WM_QUIT, 1, 0);
        }
    });
    try
    {
        Application application;
        const auto settings = MakeTestSettings();
        const int result = application.Run(GetModuleHandleW(nullptr), SW_SHOWNOACTIVATE, settings);
        done = true;
        driver.join();
        if (!failure.empty()) throw std::runtime_error(failure);
        if (result != 0) throw std::runtime_error("Application returned failure");
        std::cout << "Application initialization, fullscreen, minimize/restore, and close passed.\n";
        return 0;
    }
    catch (const std::exception& e)
    {
        done = true;
        if (driver.joinable()) driver.join();
        std::cerr << e.what() << '\n';
        return 1;
    }
}
