/*

# Bug description

After creating and destroying many desktops with CreateDesktopW/CloseDesktop, the system stutters
significantly until Desktop Window Manager (dwm.exe) is manually restarted.

# Reproduction steps

1. Open "Developer Command Prompt for VS".
2. Build the app with `cl main.cpp`.
3. Run the app with `.\main.exe`.
4. Observe that opening/closing the Start Menu is laggy.
5. Restart dwm.exe with `taskkill /f /im dwm.exe`.
6. Observe that opening/closing the Start Menu is smooth again.

# Expected output

     0 desktops created and destroyed: 240 frames per second
  1000 desktops created and destroyed: 240 frames per second
  2000 desktops created and destroyed: 240 frames per second
  3000 desktops created and destroyed: 240 frames per second
  4000 desktops created and destroyed: 240 frames per second
  5000 desktops created and destroyed: 240 frames per second
  6000 desktops created and destroyed: 240 frames per second
  7000 desktops created and destroyed: 240 frames per second
  8000 desktops created and destroyed: 240 frames per second
  9000 desktops created and destroyed: 240 frames per second

# Actual output

     0 desktops created and destroyed: 240 frames per second
  1000 desktops created and destroyed: 239 frames per second
  2000 desktops created and destroyed: 239 frames per second
  3000 desktops created and destroyed: 236 frames per second
  4000 desktops created and destroyed: 232 frames per second
  5000 desktops created and destroyed: 169 frames per second
  6000 desktops created and destroyed:  98 frames per second
  7000 desktops created and destroyed:  24 frames per second
  8000 desktops created and destroyed:   0 frames per second
  9000 desktops created and destroyed:   0 frames per second

# Machine specs

This was tested on a machine with:

- Windows 11 build 26300.10251
- Intel Core Ultra 9 275HX
- NVIDIA GeForce RTX 5090 Laptop GPU, driver version 32.0.16.2147
- 240 Hz display

*/

#include <windows.h>

#include <dwmapi.h>
#include <stdio.h>

#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")
#pragma comment(lib, "dwmapi.lib")

constexpr UINT32 NUM_DESKTOPS = 9000;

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

    for (int i = 0; i <= NUM_DESKTOPS; i++)
    {
        if (i % 1000 == 0)
        {
            wprintf(L"%6d desktops created and destroyed: %3d frames per second\n", i, MeasureFramesPerSecond(hwnd));
        }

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
