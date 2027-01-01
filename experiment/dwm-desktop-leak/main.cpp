// Windows bug: every desktop that is created and closed leaves something behind in dwm.exe, which makes it slower.
// After thousands of desktops, the whole screen stutters, even after this app has ended.
//
// Run this in the Developer PowerShell for Visual Studio. Save your work first:
//     cl main.cpp
//     .\main.exe
//
// Output on Windows 11 build 26300.10251, with an Intel Core Ultra 9 275HX, an NVIDIA GeForce RTX 5090 Laptop GPU and a
// 240 Hz monitor:
//        0 desktops: 240 frames per second
//     1000 desktops: 240 frames per second
//     2000 desktops: 240 frames per second
//     3000 desktops: 239 frames per second
//     4000 desktops: 163 frames per second
//     5000 desktops: 100 frames per second
//     6000 desktops:  59 frames per second
//     7000 desktops:  10 frames per second
//
// To fix the screen afterwards, sign out, or run this as an administrator:
//     taskkill /f /im dwm.exe
//
// Nothing is left behind if another handle keeps the desktop open the whole time.

#include <windows.h>

#include <dwmapi.h>
#include <stdio.h>

#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")
#pragma comment(lib, "dwmapi.lib")

// Moves the window for 3 seconds. DWM has to draw a new frame each time.
int MeasureFramesPerSecond(HWND hwnd)
{
    Sleep(1000);

    int frames = 0;
    ULONGLONG startTime = GetTickCount64();
    while (GetTickCount64() - startTime < 3000)
    {
        MSG msg;
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE))
        {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        SetWindowPos(hwnd, nullptr, frames % 500, 0, 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        DwmFlush(); // Waits for the next frame.
        frames++;
    }
    return frames / 3;
}

int wmain()
{
    WNDCLASSW wc = {};
    wc.lpfnWndProc = DefWindowProcW;
    wc.hInstance = GetModuleHandleW(nullptr);
    wc.hbrBackground = CreateSolidBrush(RGB(255, 0, 255));
    wc.lpszClassName = L"MagentaSquare";
    RegisterClassW(&wc);

    HWND hwnd = CreateWindowExW(WS_EX_TOPMOST, wc.lpszClassName, nullptr, WS_POPUP | WS_VISIBLE, 0, 0, 100, 100,
                                nullptr, nullptr, wc.hInstance, nullptr);
    if (hwnd == nullptr)
    {
        wprintf(L"CreateWindowExW failed: %lu\n", GetLastError());
        return 1;
    }

    for (int i = 0; i <= 7000; i++)
    {
        if (i % 1000 == 0)
        {
            wprintf(L"%4d desktops: %3d frames per second\n", i, MeasureFramesPerSecond(hwnd));
        }

        // This is the bug. There's no window and no program on the desktop.
        HDESK hDesktop = CreateDesktopW(L"Leak", nullptr, nullptr, 0, DESKTOP_CREATEWINDOW, nullptr);
        if (hDesktop == nullptr)
        {
            wprintf(L"CreateDesktopW failed: %lu\n", GetLastError());
            return 1;
        }
        CloseDesktop(hDesktop);
    }

    DestroyWindow(hwnd);
    return 0;
}
